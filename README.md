# zed-wire

The [Zed](https://zed.dev) extension for Wire, a hardware description language.

- Highlighting, outline, brackets, indentation and text objects from the
  [tree-sitter-wire](https://github.com/wire-lang/tree-sitter-wire) grammar.
- Diagnostics, hover, go to definition, references and completion from
  `wire lsp`, the language server built into the Wire compiler.

## Setup

In Zed, run `zed: install dev extension` and choose this directory.

## The language server

The extension starts `wire lsp` with the `wire` on your project's `PATH`. Zed
takes that `PATH` from your login shell started in the project's root, so a
version that mise pins for the project is the one that runs.

With no `wire` on `PATH`, it downloads one from the latest
[release](https://github.com/wire-lang/wire/releases) of the compiler, for
macOS or Linux on Arm or x86-64. It keeps the download in its own directory and
looks for a newer release once each time Zed starts. Offline, it starts the
`wire` it downloaded last.

To run another `wire`, such as one you built, set `lsp.wire.binary` in Zed's
settings, or in a project's `.zed/settings.json`:

```json
{
  "lsp": {
    "wire": {
      "binary": {
        "path": "/path/to/wire",
        "arguments": ["lsp"]
      }
    }
  }
}
```

Give `arguments` too, since Zed then passes no other arguments. A relative
`path` is relative to the project's root. With this setting the extension
neither looks on `PATH` nor downloads.

## Developing the grammar

To try a local grammar, point `[grammars.wire]` in `extension.toml` at the
checkout and a commit in it:

```toml
[grammars.wire]
repository = "file:///path/to/tree-sitter-wire"
rev = "<commit>"
```

Delete `grammars/` before reinstalling the extension: Zed keeps an existing
checkout on its old commit.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at
your option.
