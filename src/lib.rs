//! The Zed extension for Wire. It starts `wire lsp` with the `wire` on the
//! project's `PATH`, else with a `wire` it downloads from the latest release
//! of `wire-lang/wire`.
//!
//! Downloads go into the extension's work directory, one directory per
//! release: `wire-<version>/wire-<target>/wire`.

use std::fs;
use std::path::Path;

use zed_extension_api::{
    self as zed, Architecture, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus, Os, Result,
};

/// The repository whose releases hold `wire`.
const REPOSITORY: &str = "wire-lang/wire";

/// The platforms releases have archives for, with their targets.
const TARGETS: [(Os, Architecture, &str); 4] = [
    (Os::Mac, Architecture::Aarch64, "aarch64-apple-darwin"),
    (Os::Mac, Architecture::X8664, "x86_64-apple-darwin"),
    (
        Os::Linux,
        Architecture::Aarch64,
        "aarch64-unknown-linux-musl",
    ),
    (Os::Linux, Architecture::X8664, "x86_64-unknown-linux-musl"),
];

struct Wire {
    /// The downloaded `wire`, once this session has looked up the latest
    /// release.
    binary: Option<String>,
}

impl Wire {
    /// Returns the path of the downloaded `wire`, relative to the work
    /// directory. Looks up the latest release once per session.
    fn downloaded_binary(&mut self, id: &LanguageServerId) -> Result<String> {
        if let Some(binary) = &self.binary
            && is_file(binary)
        {
            return Ok(binary.clone());
        }

        let (os, arch) = zed::current_platform();
        let target = target(os, arch)?;
        let binary = match latest(id, target) {
            Ok(binary) => binary,
            Err(err) => downloaded(target).ok_or(err)?,
        };
        set_status(id, LanguageServerInstallationStatus::None);
        self.binary = Some(binary.clone());
        Ok(binary)
    }
}

impl zed::Extension for Wire {
    fn new() -> Self {
        Wire { binary: None }
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let command = match worktree.which("wire") {
            Some(path) => path,
            None => self.downloaded_binary(id)?,
        };
        Ok(zed::Command {
            command,
            args: vec!["lsp".to_owned()],
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(Wire);

/// Looks up the latest release and returns its `wire` for `target`,
/// downloading it if it is not there yet. Deletes every other download.
fn latest(id: &LanguageServerId, target: &str) -> Result<String> {
    set_status(id, LanguageServerInstallationStatus::CheckingForUpdate);
    let options = GithubReleaseOptions {
        require_assets: true,
        pre_release: false,
    };
    let release = zed::latest_github_release(REPOSITORY, options)
        .map_err(|err| format!("looking up the latest release of `wire`: {err}"))?;

    let dir = release_dir(&release.version);
    let binary = binary_path(&dir, target);
    if !is_file(&binary) {
        let name = archive_name(target);
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == name)
            .ok_or_else(|| format!("release {} of `wire` has no `{name}`", release.version))?;
        set_status(id, LanguageServerInstallationStatus::Downloading);
        download(&asset.download_url, &dir)?;
        zed::make_file_executable(&binary)?;
    }

    remove_all_but(&dir);
    Ok(binary)
}

/// Downloads the archive at `url` and unpacks it into `dir`. It unpacks into
/// a temporary directory first, so a failed download leaves `dir` alone.
fn download(url: &str, dir: &str) -> Result<()> {
    let partial = format!("{dir}.partial");
    remove(&partial);
    zed::download_file(url, &partial, DownloadedFileType::GzipTar)
        .map_err(|err| format!("downloading {url}: {err}"))?;
    remove(dir);
    fs::rename(&partial, dir).map_err(|err| format!("renaming `{partial}` to `{dir}`: {err}"))
}

/// Returns the `wire` for `target` of the newest release downloaded before.
fn downloaded(target: &str) -> Option<String> {
    let names = fs::read_dir(".")
        .ok()?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    let dir = newest(names.filter(|name| is_file(&binary_path(name, target))))?;
    Some(binary_path(&dir, target))
}

/// Returns the release directory among `names` with the highest version.
/// Names that are not `wire-<version>` are ignored.
fn newest(names: impl Iterator<Item = String>) -> Option<String> {
    names
        .filter_map(|name| Some((version_key(&name)?, name)))
        .max()
        .map(|(_, name)| name)
}

/// The numbers of the version in a release directory's name, `wire-1.2.3`.
fn version_key(dir: &str) -> Option<Vec<u64>> {
    dir.strip_prefix("wire-")?
        .split('.')
        .map(|part| part.parse().ok())
        .collect()
}

/// Deletes everything in the work directory but `keep`.
fn remove_all_but(keep: &str) {
    let Ok(entries) = fs::read_dir(".") else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_str() != Some(keep) {
            remove(entry.path());
        }
    }
}

/// Deletes a file or directory, if there is one.
fn remove(path: impl AsRef<Path>) {
    let path = path.as_ref();
    let _ = fs::remove_dir_all(path).or_else(|_| fs::remove_file(path));
}

fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file())
}

fn set_status(id: &LanguageServerId, status: LanguageServerInstallationStatus) {
    zed::set_language_server_installation_status(id, &status);
}

/// Returns the target of the release archive for a platform.
fn target(os: Os, arch: Architecture) -> Result<&'static str> {
    TARGETS
        .iter()
        .find(|(o, a, _)| *o == os && *a == arch)
        .map(|(_, _, target)| *target)
        .ok_or_else(|| {
            let targets: Vec<_> = TARGETS.iter().map(|(_, _, target)| *target).collect();
            format!(
                "`wire` has no release for {} on {}. Releases are built for {}. \
                 Put a `wire` on `PATH`, or set `lsp.wire.binary` in Zed's settings.",
                os_name(os),
                arch_name(arch),
                targets.join(", "),
            )
        })
}

fn os_name(os: Os) -> &'static str {
    match os {
        Os::Mac => "macOS",
        Os::Linux => "Linux",
        Os::Windows => "Windows",
    }
}

fn arch_name(arch: Architecture) -> &'static str {
    match arch {
        Architecture::Aarch64 => "64-bit Arm",
        Architecture::X86 => "32-bit x86",
        Architecture::X8664 => "x86-64",
    }
}

/// The directory a release's archive unpacks into, from its tag, `v1.2.3`.
fn release_dir(tag: &str) -> String {
    format!("wire-{}", tag.strip_prefix('v').unwrap_or(tag))
}

fn archive_name(target: &str) -> String {
    format!("wire-{target}.tar.gz")
}

/// The path of `wire` in a release directory. The archive holds one
/// directory, `wire-<target>`.
fn binary_path(dir: &str, target: &str) -> String {
    format!("{dir}/wire-{target}/wire")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_of_supported_platforms() {
        let cases = [
            (Os::Mac, Architecture::Aarch64, "aarch64-apple-darwin"),
            (Os::Mac, Architecture::X8664, "x86_64-apple-darwin"),
            (
                Os::Linux,
                Architecture::Aarch64,
                "aarch64-unknown-linux-musl",
            ),
            (Os::Linux, Architecture::X8664, "x86_64-unknown-linux-musl"),
        ];
        for (os, arch, expected) in cases {
            assert_eq!(target(os, arch), Ok(expected));
        }
    }

    #[test]
    fn unsupported_platform_names_it_and_lists_the_targets() {
        let err = target(Os::Windows, Architecture::X8664).unwrap_err();
        assert_eq!(
            err,
            "`wire` has no release for Windows on x86-64. Releases are built for \
             aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-musl, \
             x86_64-unknown-linux-musl. Put a `wire` on `PATH`, or set `lsp.wire.binary` \
             in Zed's settings."
        );
        assert!(target(Os::Linux, Architecture::X86).is_err());
    }

    #[test]
    fn paths_of_a_release() {
        let dir = release_dir("v0.2.0");
        assert_eq!(dir, "wire-0.2.0");
        assert_eq!(
            binary_path(&dir, "x86_64-unknown-linux-musl"),
            "wire-0.2.0/wire-x86_64-unknown-linux-musl/wire"
        );
        assert_eq!(
            archive_name("aarch64-apple-darwin"),
            "wire-aarch64-apple-darwin.tar.gz"
        );
    }

    #[test]
    fn newest_compares_versions_by_number() {
        let names = ["wire-0.9.0", "wire-0.10.0", "wire-0.2.1"].map(String::from);
        assert_eq!(newest(names.into_iter()), Some("wire-0.10.0".to_owned()));
    }

    #[test]
    fn newest_ignores_other_entries() {
        let names = ["wire-0.3.0.partial", "wire-0.2.0", "notes", "wire-"].map(String::from);
        assert_eq!(newest(names.into_iter()), Some("wire-0.2.0".to_owned()));
        assert_eq!(newest(std::iter::empty()), None);
    }
}
