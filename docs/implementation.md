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

For Chisel and SpinalHDL projects, the Scala extension owns Scala file associations
and Metals. One HDL contributes snippets and an opt-in Scala adapter on
the existing `one-hdl` server. Standard symbols, module references, definition,
hover and completion share its index. Go to Implementation uses the server's
verified build record for Scala ↔ RTL. See the [setup and example](../README.md#chisel-and-spinalhdl-navigation).
The local [counter example](../demo/chisel/Counter.scala) and [Zed tasks](../.zed/tasks.json)
exercise the Chisel-to-SystemVerilog workflow. Run `node scripts/check-chisel.mjs`
with Scala CLI to compile the default snippet expansions.

## M17 cross-language interface checks

Core and the BSV grammar are pinned to local revision `fbb5caa`. The
server probe requires `OneHDLInterfaces = 1`. Standard call hierarchy
items carry a summary of port, direction, width and parameter/generic
checks. The full report is available from `OneHDL/design` and the CLI.
[Interface tests](../core/crates/hdl-lsp/tests/interfaces_smoke.py) run in
`cargo xtask check` with fixture RTL. Core also regenerated RTL using
BSC 2026.07.1 on macOS arm64 and checked optional digest invalidation.

The local extension and both native servers built on macOS arm64. In an
isolated Zed session a relay requested outgoing calls after opening a
modified mixed fixture. The response identified the unknown port on
Bridge and missing BSC RTL on mkWrapper. Visual rendering of the item
detail, vendor elaboration and remote hosts still need verification.

## M16 mixed design hierarchy

The Core submodule and the BSV grammar share local revision `e9b281d`.
The unified server resolves unique instance paths across Verilog/SV, VHDL
and BSV from the active design snapshot. Library-qualified entities,
architecture bodies, component instances, synthesized BSV modules and BVI
wrappers have distinct edges. Package imports are separate dependencies.
See the [sample and setup](../README.md#mixed-hdl-hierarchy-development).

On macOS arm64 the [mixed protocol suite](../core/crates/hdl-lsp/tests/design_smoke.py)
runs under `cargo xtask check`. The server probe also checks `OneHDLDesign`.
An isolated Zed session synchronized the three source languages using the
rebuilt BSV grammar. A relay injected standard call hierarchy requests on
the session and received Bridge and mkWrapper under top. No BSV syntax
diagnostics remained on the fixture. Visual verification of the hierarchy
picker, vendor elaboration and remote platforms remains pending.

## M15 VHDL and Bluespec project diagnostics

Core and the BSV grammar now use local revision `4e5d532`. VHDL and
Bluespec opt in to the unified server. The existing standalone BSV server
remains available. The host allowlist and selected tools must both include
the compiler. See [settings and manifests](../README.md#project-diagnostics-on-save-development).

On macOS arm64, the extension tests, Clippy, `cargo xtask check`, native
probes and WASM build passed. An isolated desktop session opened both
languages with `ghdl` and `bsc` enabled and negotiated save notifications.
A test relay sent synthetic save notifications after open and observed
both compiler sources in the diagnostics sent to Zed. The
[protocol suite](../core/crates/hdl-lsp/tests/compilers_smoke.py) also
ran with GHDL 6.1.0 and BSC 2026.07.1. Visual annotations after an actual
keyboard save, remote hosts, Linux and Windows remain unverified.

## M14 project diagnostics

The local Core and BSV grammar revisions are both `c5110f0`, including
the Scala fixes from `a7ba293`. The extension passes selected compiler
IDs through initialization options and retains the server host allowlist.
The server owns snapshot validation, compiler selection and LSP publishing.
See [configuration](../README.md#project-diagnostics-on-save-development).

On macOS arm64, 2026-12-13, eight extension tests, Clippy, manifest checks,
native server probes and the WASM build passed. An isolated Zed 1.32.0
session using local grammars negotiated save notifications with
`projectDiagnostics: ["slang"]` and synchronized `chip.sv`. Core's
[protocol test](../core/crates/hdl-lsp/tests/diagnostics_smoke.py) covered
real Slang output, multi-root invalidation and cancellation. Visual verification
of editor annotations after a save is pending. The revision is local only.


## M10 desktop verification

On 2026-12-13, Zed 1.32.0 on macOS arm64 ran the local WASM extension,
Scala 0.2.5, Metals 1.6.9 and the server built from Core `8fb55d6`.
The regeneration test used `a7ba293` for the submodule and BSV grammar. The test used local grammar
artifacts. A fresh grammar download requires publishing the Core commit.

To repeat, copy each of `core/fixtures/spinalhdl` and `core/fixtures/chisel`
to its own workspace. In the first root run
`one-hdl-lsp --source-map Top.v Counter.scala Top.scala > .onehdl-map.json`.
In the second run
`one-hdl-lsp --source-map Counter.sv Counter.scala > .onehdl-map.json`.
Use the [Scala settings](../README.md#chisel-and-spinalhdl-navigation)
and keep One HDL enabled for both RTL languages.

- Go to Implementation twice took `Counter.scala:13` to `Top.v:51` and back
  in SpinalHDL. In Chisel it took `Counter.scala:19` to `Counter.sv:11` and back.
- Chisel line 15 returned RTL lines 7 and 10. Zed landed on 10. The reverse
  request returned Scala lines 15 and 17 and landed on 17. RTL line 7 led
  back to Scala line 15. The editor controls which destination becomes active.
- For `object Ordinary { val msg: String = "scala" }`, Metals returned the
  type of `msg` on hover and One HDL returned no hover or diagnostics.
  Initial navigation can wait for the Metals presentation compiler.

### Choosing between two outputs

In a temporary copy of the SpinalHDL fixture, duplicate `Top.v` as
`Other.sv` to simulate two generated files. Record both groups with
`one-hdl-lsp --source-map Top.v Counter.scala Top.scala Other.sv Counter.scala > .onehdl-map.json`.
From `Counter.scala:13`, Go to Implementation opened a multibuffer.
With the macOS keymap we switched to `Top.v` using ⌘↓, and on the second
run switched back to `Other.sv` using ⌘↑. Open Excerpts (⌥Enter) opened
each selected file. Both requests from line 51 returned to Scala line 13.
Moving to an excerpt can put the caret on a context line. In this fixture
line 49 had no mapping, so we moved to the assignment on line 51.

### Importing an sbt workspace

The macOS test used sbt 1.10.11, Scala 2.13.18 and JDK 17 with two
subprojects (Chisel 7.17.0 and SpinalHDL 1.15.1). Metals ran
`sbt bloopInstall`, connected to Bloop 2.1.2, indexed the workspace and
compiled both targets. The first start retried while dependencies were
downloading. Metals reported indexing warnings for the SpinalHDL dependency
source `Data.scala`. Hover resolved both `Component` and `Module`.

The earlier multi-target test used copied RTL with qualified paths.
For the separate regeneration test, run
`sbt compile 'chisel/runMain Generate' 'spinalhdl/runMain demo.Generate'`
in the two-project fixture. Record the three outputs using the
[Core build example](../core/README.md#scala-hardware-in-vs-code-and-zed).
Keep the original comments. Each project contains both `Top.scala` and
`Counter.scala`. We verified the same round trips with One HDL alone and
after Metals 1.6.9 indexed and compiled both targets through Bloop 2.1.2.
The cold import required retries while downloading SemanticDB. The later
Core pin `c5110f0` passed the same 45 protocol queries per client profile.
The table uses one-based lines.

| Project | Scala | Generated RTL | Return |
| --- | --- | --- | --- |
| Chisel | Counter.scala 17 | Counter.sv 57 | Lines 15 and 17 offered, caret on 17 |
| Chisel | Top.scala 6 | Top.sv 5 | Top.scala 6 |
| SpinalHDL | Counter.scala 13 | Top.v 51 | Counter.scala 13 |
| SpinalHDL | Top.scala 14 | Top.v 30 | Top.scala 14 |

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
| BSV LSP | `bsv-lsp` starts from `PATH`; malformed input shows `Unexpected BSV syntax`; symbols/completion/hover/definition verified by `cargo xtask check` (LSP `tests/smoke.py`) |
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
