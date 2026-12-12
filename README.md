# zen-verilog

Zed extension for **Verilog**, **SystemVerilog**, **Bluespec SystemVerilog**, **VHDL**,
**Tcl**, and **XDC**, based on
[someone13574/zed-verilog-extension](https://github.com/someone13574/zed-verilog-extension).

The extension keeps the upstream Tree-sitter grammar and language-server download logic,
and extends it with: separate Verilog file associations, 28 snippets, explicit default
language servers for formatting + completion, an independent BSV grammar with a companion
LSP, highlighting for VHDL/Tcl/XDC, and a small verification suite.

## Features

| Capability | Status |
|---|---|
| Verilog syntax: `.v`, `.vh`, `.vl` | Tree-sitter highlighting, brackets, indents, outline |
| SystemVerilog syntax: `.sv`, `.svh` | Tree-sitter highlighting, brackets, indents, outline |
| Bluespec SystemVerilog: `.bsv` | Independent Tree-sitter grammar, highlighting, brackets, and BSV LSP (diagnostics, symbols, completion, hover, definition) |
| VHDL: `.vhd`, `.vhdl` | Tree-sitter highlighting and brackets |
| Tcl: `.tcl` | Tree-sitter highlighting and brackets |
| XDC: `.xdc` | Tcl grammar with XDC file association and highlighting |
| Snippets | 14 Verilog + 14 SystemVerilog snippets |
| Diagnostics | Verible, slang, and BSV syntax diagnostics |
| Completion | slang-server and BSV LSP |
| Hover | slang-server, Verible (`--lsp_enable_hover`), and BSV LSP |
| Go to definition / references / document symbols | Verible and slang; BSV LSP supports definition and document symbols (no references) |
| Formatting | Verible language server: full document and range formatting |
| Format on save | Not forced by the extension; configure it in Zed settings |

## Quick start

### Requirements

- Zed (tested against 1.31.0; upstream baseline was 1.30.2)
- Rust via `rustup`
- The `wasm32-wasip2` target: `rustup target add wasm32-wasip2`
- `bsv-lsp` on `PATH` for BSV diagnostics, symbols, completion, hover, and definition
  (build it from [`bsv-lsp`](crates/bsv-lsp); the extension reports `bsv-lsp not found in PATH`
  if it is missing)

Clone with `git clone https://github.com/Chaleyu/zed-one-verilog.git`.
The extension, BSV server and BSV grammar share the root Cargo workspace and lockfile.
The release script builds both the extension and the host BSV server.
Install the server with `cargo install --locked --path crates/bsv-lsp` and ensure Cargo's bin directory is on PATH.
Node.js and a C compiler are required for verification and the native parser.

### Build

```sh
cargo build --target wasm32-wasip2
node scripts/verify.mjs
cargo test
# or run the full release build + verification:
./scripts/build.sh
```

### Updating the BSV parser

Zed checks out the main repository at the commit in `[grammars.bsv]` and compiles
`crates/bsv-grammar/src/parser.c`. After changing the grammar, regenerate the parser
and commit the grammar sources first. Set the manifest pin to that commit in a
second commit and push both together. Keep the pinned commit reachable when merging.
The verification script needs the pinned revision in local Git history.

When migrating an existing development installation, move the old generated
`grammars/bsv` checkout and `grammars/bsv.wasm` aside before rebuilding in Zed.
Zed checks that the cached checkout's origin matches the manifest.

### Install as a dev extension

1. Open Zed.
2. Run `zed: install dev extension` from the command palette.
3. Select this directory.
4. Open a `.v`, `.sv`, `.bsv`, `.vhd`, `.vhdl`, `.tcl`, or `.xdc` file.

If the upstream **Verilog** extension is installed, disable it while testing; both extensions
register the `verible` and `slang` language-server IDs.

Zed builds the Rust/WASM part during dev-extension installation. **Both `cargo` and
`rustc`** must be on the login-shell `PATH` that Zed sees; installing Rust via rustup
normally takes care of this. If installation fails with
`running rustc: No such file or directory`, add the toolchain's `bin` directory to your
shell startup file, restart Zed, and retry.

If you build manually, the artifact is at
`target/wasm32-wasip2/debug/zen_verilog.wasm` (or `release/` with `--release`).

Language servers are downloaded on first use when they are not already on `PATH`.
Downloads go through GitHub and require the `download_file` capability declared in
`extension.toml`; the default Zed capability settings allow it.

## Language servers

| Server | Default | Main capabilities |
|---|---|---|
| `verible` | Yes | Formatting (full/range), diagnostics, definitions, references, symbols, rename, hover |
| `slang` | Yes | Completion, hover, definitions, references, diagnostics |
| `veridian` | Opt-in | Alternative SystemVerilog language server |
| `svls` | Opt-in | Alternative SystemVerilog language server |
| `bsv` | Yes | BSV syntax diagnostics, document symbols, completion, hover, definition |

Verible and slang are both enabled by default because they cover different gaps: Verible
supplies the formatter and navigation; slang supplies completion and hover. If duplicate
diagnostics are undesirable, choose one explicitly:

```jsonc
// ~/.config/zed/settings.json
{
  "languages": {
    "Verilog": {
      "language_servers": ["verible", "slang"]
    },
    "SystemVerilog": {
      "language_servers": ["verible", "slang"]
    }
  }
}
```

Use `["verible"]` when you only need formatting/diagnostics, or `["slang"]` when you only
need completion/hover. To enable an alternative server, name it explicitly:
`["veridian", "..."]` or `["svls", "..."]`.

## BSV grammar and LSP

BSV does not use the upstream SystemVerilog grammar. The extension consumes the
independent grammar in [`bsv-grammar`](crates/bsv-grammar), maintained from the official BSC
language reference rather than a copied third-party query. The companion
[`bsv-lsp`](crates/bsv-lsp) is a small syntax-aware server; it is not a compiler and does not
elaborate or simulate designs. Both BSV packages live under `crates/`.

Verified in Zed 1.31.0: `.bsv` reports **Bluespec SystemVerilog**, highlighting is active,
`bsv-lsp` starts from `PATH`, open-file symbols are returned, and a malformed buffer shows
`Unexpected BSV syntax`. The server's completion, hover, and definition were also checked
with a JSON-RPC smoke test (`python3 tests/smoke.py` in `crates/bsv-lsp`).

The grammar is a core-coverage MVP, not a complete implementation of all 299 official BNF
rules. Add constructs with focused examples and parser tests; see `crates/bsv-grammar/README.md`.
## Formatting

Verible LS advertises both `textDocument/formatting` and `textDocument/rangeFormatting`,
so the formatter should be selected explicitly:

```jsonc
{
  "languages": {
    "Verilog": {
      "formatter": "language_server",
      "format_on_save": "off"
    },
    "SystemVerilog": {
      "formatter": "language_server",
      "format_on_save": "off"
    }
  }
}
```

Formatting honors the `SystemVerilog` tab size for both languages because Verible is a
single shared server. For per-project style, use `.rules.verible_format`; for lint rules,
place `.rules.verible_lint` at the worktree root (it is passed as `--rules_config` only
when the file exists).

## Snippets

The snippets come from `one-verilog` and are registered at the top level of
`extension.toml`:

- `snippets/verilog.json` — 14 snippets (`module`, `paramod`, `always`, `assign`, `case`, ...)
- `snippets/systemverilog.json` — 14 snippets (`interface`, `package`, `class`, `always_ff`, `assert`, ...)

Zed uses the first prefix when a snippet defines multiple prefixes. Snippets are triggered
through the normal completion menu; no custom command is required.

## Configuration

Language servers can be configured with Zed's standard `lsp` settings. For example:

```jsonc
{
  "lsp": {
    "verible": {
      "binary": {
        "path": "/usr/local/bin/verible-verilog-ls",
        "arguments": ["--lsp_enable_hover"]
      }
    },
    "slang": {
      "binary": {
        "path": "/usr/local/bin/slang-server"
      }
    }
  }
}
```

If `binary.path` is set, Zed uses that executable and skips the extension download.
Otherwise the extension checks the current worktree's `PATH`, its versioned cache, and then GitHub releases.
The extension verifies the SHA-256 of each managed executable after extraction and before cache reuse.
User-installed binaries are outside this check. When updating a release, verify the archive against the
GitHub release digest, then record the extracted executable's SHA-256 alongside the asset name in
`src/language_server/executables.sha256`.

## Scope

This project covers editing support for the six file types listed above. BSV has an
independent grammar and LSP; VHDL, Tcl, and XDC currently get grammar-level highlighting
and file association only. Project hierarchy trees, waveform panels, and Vivado workflows
are **out of scope** for this iteration.

ChipSel is a Chisel/Scala dialect whose sources use `.scala`; it cannot be selected by
file suffix without taking over ordinary Scala files. Zed 1.31.0 has **no built-in Scala
highlighting** (opening a `.scala` file shows `Unknown` and prompts to install the official
`scala` extension). Install that extension for ChipSel sources; this extension
deliberately does not claim `.scala`. See the feasibility docs for the wider Zed
capability analysis:

- [Implementation notes](docs/implementation.md)
- [Feasibility framework](docs/feasibility-framework.zh-CN.md)
- [Feature inventory](docs/feature-inventory.zh-CN.md)
- [Zed capability boundary](docs/zed-capability-boundary.zh-CN.md)
- [Command feasibility matrix](docs/command-feasibility.csv)

## Development checks

Use Python 3.11+ for the query check. Missing non-BSV grammar checkouts are fetched at the pinned revisions.


```sh
node scripts/verify.mjs          # manifest, language configs, snippets, server dispatch
python3 scripts/check-queries.py
cargo test --locked --workspace
cargo build --locked -p bsv-lsp
python3 crates/bsv-lsp/tests/smoke.py
python3 crates/bsv-lsp/tests/benchmark.py
cargo check --target wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

The tests do not download language-server releases. `tests/manifest.rs` checks the
manifest, both language configs, both snippet files, and safe binary paths.

## License and attribution

This project is licensed under MIT OR Apache-2.0, matching the upstream extension.
The language server download implementations and Verilog/SystemVerilog Tree-sitter queries
are derived from [zed-verilog-extension](https://github.com/someone13574/zed-verilog-extension).
The BSV grammar and query are maintained in [`bsv-grammar`](crates/bsv-grammar)
(MIT); the BSV server is in [`bsv-lsp`](crates/bsv-lsp) (MIT). The snippets are derived from
[one-verilog](../one-verilog) (MIT). See `COPYRIGHT` and `LICENSE-*`.
