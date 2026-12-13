# Implementation notes

Baseline: [`someone13574/zed-verilog-extension`](https://github.com/someone13574/zed-verilog-extension) 0.0.19.

## What changed

| Area | Upstream | one-hdl |
|---|---|---|
| Language IDs | `SystemVerilog` handled `.v`, `.vh`, `.sv`, `.svh` | `Verilog` handles `.v/.vh/.vl`; `SystemVerilog` handles `.sv/.svh`; `Bluespec SystemVerilog` handles `.bsv`; `VHDL` handles `.vhd/.vhdl`; `Tcl` handles `.tcl`; `XDC` handles `.xdc` |
| Queries | `languages/systemverilog` only | `languages/verilog` has its own copies of highlights/brackets/indents/outline/injections; `languages/bsv` uses the independent tree-sitter-bsv query; `languages/vhdl`, `languages/tcl`, `languages/xdc` add highlighting and brackets |
| Snippets | none | 14 Verilog + 14 SystemVerilog + 10 Chisel snippets for Scala, registered in `extension.toml` |
| Default servers | all four declared; upstream README says slang only | `one-hdl` + `verible` + `slang` default; `veridian`/`svls` opt-in |
| Verible args | indentation + optional lint rules | adds `--lsp_enable_hover`; only passes `--rules_config` when `.rules.verible_lint` exists |
| Downloads | tar/zip extraction only | sets executable bit on Unix after download |
| Grammars | one SystemVerilog grammar | systemverilog, independent bsv (`core/grammars/tree-sitter-bsv`), vhdl (`alemuller/tree-sitter-vhdl`), tcl (`tree-sitter/tree-sitter-tcl`) |
| Tests | network release-asset tests | host-side manifest/language/snippet/path tests; `scripts/verify.mjs` for local checks |

For Chisel and ChipSel projects, the Scala extension owns Scala file associations
and Metals. One HDL contributes only `snippets/scala.json` to Scala buffers.
The local [counter example](../demo/chisel/Counter.scala) and [Zed tasks](../.zed/tasks.json)
exercise the Chisel-to-SystemVerilog workflow. Run `node scripts/check-chisel.mjs`
with Scala CLI to compile the default snippet expansions.

## Why Verible and slang are both enabled

- Verible supplies formatting (`textDocument/formatting` and `rangeFormatting`), diagnostics, definitions, references, symbols, rename, and hover.
- slang-server supplies completion and hover, which Verible LS does not provide.
- Enabling both gives the requested feature set out of the box. The tradeoff is duplicate diagnostics; users can select one server in Zed settings.

## Formatting

The formatter is the Verible language server. Zed settings must select it:

```jsonc
{
  "languages": {
    "Verilog": { "formatter": "language_server", "format_on_save": "off" },
    "SystemVerilog": { "formatter": "language_server", "format_on_save": "off" }
  }
}
```

The extension cannot contribute this setting; Zed language settings are user-owned.

## Known limits

- Verible is one shared server for both languages. Its `--indentation_spaces` comes from the
  `SystemVerilog` tab size (retained from upstream). Use `.rules.verible_format` for a
  project-specific style.
- Default Verible + slang can double-report diagnostics.
- Language-server downloads are pinned to upstream release tags. Offline environments should
  install binaries and set `lsp.<server>.binary.path`.
- Release-asset downloads for Verible and slang were exercised in Zed 1.31.0 on macOS arm64. Other platforms are untested.
- Zed's dev-extension builder runs `rustc` from the login-shell `PATH`. If installation fails
  with `running rustc: No such file or directory`, add the Rust toolchain to the shell startup
  file and restart Zed. `rust-toolchain.toml` pins the channel and the `wasm32-wasip2` target.
- Snippets, grammar outline, diagnostics, completion, and hover were verified in Zed 1.31.0. Formatting still requires the user to select `"formatter": "language_server"`; that host path has not yet been exercised.
- VHDL, Tcl, and XDC are highlighting-only. No snippets, language server, or formatter is registered for them.
- Zed loads `tree-sitter-bsv` directly. Both native servers share the `hdl-bsv` analysis library, which depends on the same grammar in Core (MIT). The manifest pins the core submodule commit with `path = "grammars/tree-sitter-bsv"`.
- `bsv-lsp` is a syntax-aware companion, not a compiler: diagnostics are syntax-only; definition lookup is name-based across open documents; rename/references/formatting are not implemented.
- BSV grammar coverage is a core MVP, not all 299 official BNF rules; see `core/grammars/tree-sitter-bsv/README.md`.

## Verification

```sh
node scripts/verify.mjs
cargo test
cargo check --target wasm32-wasip2
cargo clippy --target wasm32-wasip2 -- -D warnings
```

## Host verification

Environment: Zed 1.31.0, macOS arm64, Rust 1.100.1 with `wasm32-wasip2`. The extension was installed
with `zed: install dev extension` against the project checkout and Zed rebuilt the index
(`extensions updated. loading 1`).

| Check | Result |
|---|---|
| `.v` association | `blink.v` reports **Verilog** in the status bar |
| `.sv` association | `top.sv` reports **SystemVerilog** in the status bar |
| `.bsv` association | `test.bsv` reports **Bluespec SystemVerilog** in the status bar; independent grammar highlighting is active |
| BSV LSP | `bsv-lsp` starts from `PATH`; malformed input shows `Unexpected BSV syntax`; symbols/completion/hover/definition verified by `core/crates/one-hdl-lsp/tests/smoke.py` |
| `.vhd` association | `test.vhdl` reports **VHDL** in the status bar; keywords/types are highlighted |
| `.tcl` association | `test.tcl` reports **Tcl** in the status bar; commands and strings are highlighted |
| `.xdc` association | `test.xdc` reports **XDC** in the status bar; Tcl commands are highlighted |
| Tree-sitter outline | `cmd-shift-o` lists `module top` and `blink u_blink` |
| Snippets | Typing `mod` in a Verilog buffer offers `Module` / `mod` with the description `Insert a Verilog module.` |
| Verible | Downloaded to `extensions/work/one-hdl/verible-v0.0-4080-ga0a8d8eb-macOS` and started with `--lsp_enable_hover --indentation_spaces 4`; diagnostics appear in the editor |
| slang | Downloaded to `extensions/work/one-hdl/slang-server`, started in the worktree, and supplies completion/hover |
| Formatting | Verible returns `documentFormatting` and `rangeFormatting` edits in a direct LSP probe; Zed's editor command still requires the user setting below and was not exercised |

Formatting is intentionally not forced by the extension; see the README for the required language setting.

## Shared core in 0.7.0

The default `one-hdl` adapter resolves `one-hdl-lsp` on PATH. The native service and the BSV grammar live in the pinned core submodule. Zed retains its extension WASM, language queries and snippets. Slang and Verible continue to provide semantic analysis and formatting.

## 0.8.2 host verification

The WASM adapter and BSV grammar pin use Core `de606dc`. The standard LSP
path reads each root's `files.f` or scans that root. Definitions, callers and
port suggestions use the scoped structural index. The separate `OneHDL/project`
report exposes sources, open versions, dependencies and ambiguity for clients
that request it. Zed needs no custom request for navigation. Macro expansion
and full elaboration still depend on Slang.

On macOS arm64, Zed 1.32.0 loaded `one-hdl` from an isolated profile with
copies of the demo files. With only Core for Verilog/SV, F12 on `blink` in
`top.sv` opened `blink.v`. A document change raised a syntax diagnostic and
a correction cleared it. The trace also contained a completion request.
`bsv-lsp` initialized and opened `test.bsv` independently.

With `one-hdl`, `slang` and `verible` enabled together, a broken module header
in `top.sv` produced syntax diagnostics from all three. Restoring the file
removed that syntax error. Verible still reported the original missing final
newline, and Slang also reported an assignment conflict in the demo. Do not
interpret the number of diagnostics as the number of distinct errors.
The default combination is unchanged. Hover and the content of completion
menus were not visually verified in this run. The test used a clean profile,
leaving migration of an existing user's extension state untested.

`cargo xtask check` exercises the v1 fixtures, nested lists, cycles, packages,
include edges, open overlays and 100 comparisons against a cold index. The
PATH check rejected a missing executable and an older version in separate
temporary directories. Run `cargo xtask queries` for the language queries.

## 0.9.3 validation

Core `d1afe9d` supplies both native servers and the pinned BSV grammar.
`cargo xtask check`, `cargo xtask queries` and `scripts/build.sh` passed on
macOS arm64. `one-hdl-lsp --project demo/blink.v` saw both demo sources and
the instance reference. The shared smoke suite checks include, import and
instance witnesses, duplicate definitions and dynamic UVM warnings.

Run `python3 core/scripts/build.py target/platform` and then
`node scripts/platform-report.mjs` after building the native servers.
The local report verifies the core binary, license notices, protocol versions
and BSV command. CI builds that report separately for each host.

Cross-file edits remain unavailable through this adapter. A real Zed session
did not verify accepting, declining and undoing a multi-file WorkspaceEdit in
this candidate. Use the read-only project report and inspect changes manually.
The prior host observations above apply to 0.8.2 only.
