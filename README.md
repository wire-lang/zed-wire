# zed-wire

The [Zed](https://zed.dev) extension for Wire, a hardware description language.

- Highlighting, outline, brackets, indentation and text objects from the
  [tree-sitter-wire](https://github.com/wire-lang/tree-sitter-wire) grammar.
- Diagnostics, hover, go to definition, references and completion from
  `wire lsp`, the language server built into the Wire compiler.

## Setup

The extension starts the `wire` it finds on your `PATH`. Install the compiler
from its checkout:

```sh
cargo install --path .
```

Then, in Zed, run `zed: install dev extension` and choose this directory.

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
