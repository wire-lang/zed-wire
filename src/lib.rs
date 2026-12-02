//! The Zed extension for Wire: it starts `wire lsp` with the `wire` found
//! on the worktree's `PATH`.

use zed_extension_api::{self as zed, LanguageServerId, Result};

struct Wire;

impl zed::Extension for Wire {
    fn new() -> Self {
        Wire
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let command = worktree
            .which("wire")
            .ok_or_else(|| "`wire` is not on PATH; install the Wire compiler".to_owned())?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".to_owned()],
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(Wire);
