# One HDL for Zed

One HDL is a Zed extension for **Verilog**, **SystemVerilog**, **Bluespec SystemVerilog**,
**VHDL**, **Tcl**, and **XDC**.

It uses Tree-sitter for syntax highlighting across all six languages. Its Rust language
servers support BSV editing and offer module navigation, instance generation,
and port completion for Verilog and SystemVerilog. Verible and Slang provide formatting
and semantic analysis.

Version 1.0.0 shares [One HDL Core](https://github.com/Chaleyu/one-hdl-core)
with the VS Code extension. The Zed extension ID changes from `zen-verilog` to
`one-hdl`. Disable the old extension and install the new one. If your language
settings list servers explicitly, include `one-hdl` to use structural navigation.

## Features

| Capability | Status |
|---|---|
| Verilog syntax: `.v`, `.vh`, `.vl` | Tree-sitter highlighting, brackets, indents, outline |
| SystemVerilog syntax: `.sv`, `.svh` | Tree-sitter highlighting, brackets, indents, outline |
| Bluespec SystemVerilog: `.bsv` | Independent Tree-sitter grammar, highlighting, brackets, and BSV LSP (diagnostics, symbols, completion, hover, definition) |
| VHDL: `.vhd`, `.vhdl` | Tree-sitter highlighting and brackets |
| Tcl: `.tcl` | Tree-sitter highlighting and brackets |
| XDC: `.xdc` | Tcl grammar with XDC file association and highlighting |
| Snippets | 14 Verilog, 14 SystemVerilog and 10 [Chisel snippets for Scala](#chisel-and-chipsel) |
| Diagnostics | Verible, slang, and BSV syntax diagnostics |
| Completion | One HDL port names, slang-server and BSV LSP |
| Hover | slang-server, Verible (`--lsp_enable_hover`), and BSV LSP |
| Go to definition / references / document symbols | One HDL module navigation, Verible and slang. BSV LSP supports definition and document symbols (no references) |
| Formatting | Verible language server: full document and range formatting |
| Format on save | Not forced by the extension; configure it in Zed settings |

## 1.0.0 pre-release

Use the [tagged source](https://github.com/Chaleyu/zed-one-hdl/releases/tag/v1.0.0)
with `git clone --branch v1.0.0 --recurse-submodules https://github.com/Chaleyu/zed-one-hdl.git`.
The platform archives contain the two native servers, checksums and notices.
Verify the companion SHA-256 file and extract into a versioned directory
on PATH, or build both servers as below. Install this checkout as a Zed
development extension. GitHub source ZIPs omit the pinned Core submodule.

Keep the previous checkout and its server directory. To roll back, switch
both together, run `node scripts/check-servers.mjs` in that checkout and
restart Zed. If highlighting fails after switching, rebuild grammars from
the pinned sources. If navigation fails, check both server versions on the
PATH inherited by Zed. Verible and Slang are separate dependencies.

The public ID and structural server key are `one-hdl`. The BSV server key
is `bsv`. Version 1.x keeps these names and uses Core schema 1. Project
impact is a read-only preview. Guarded cross-file edits and simulation
orchestration remain VS Code features. The native matrix covers macOS
arm64, Linux x64 glibc and Windows x64. Zed desktop verification is limited
to macOS. Remote SSH and WSL are pending. No registry upload is implied.

## Quick start

### Requirements

- Zed (extension loading and LSP integration tested with 1.32.0 on macOS)
- Rust via `rustup`
- The `wasm32-wasip2` target: `rustup target add wasm32-wasip2`
- Node.js, Python 3.11+ and a C compiler for verification
- `one-hdl-lsp` for Verilog/SystemVerilog and `bsv-lsp` for Bluespec on the PATH Zed inherits

Clone the extension and its pinned Rust workspace together. From an existing
checkout, run `git submodule update --init core` after switching revisions.

```sh
git clone --recurse-submodules https://github.com/Chaleyu/zed-one-hdl.git
cd zed-one-hdl
cargo build --manifest-path core/Cargo.toml --locked --release --bins
export PATH="$PWD/core/target/release:$PATH"
node scripts/check-servers.mjs
```

Start Zed with this PATH or configure the same location in its shell environment.
The extension and core use separate Cargo lockfiles. Run **One HDL: Verify
server versions on PATH** in this checkout to check the paths inherited by a Zed
task. Both commands must report 1.0.0. The check also requires structure and
project protocol v1. If the paths are stale, put this build first on PATH and
restart Zed. The check neither installs nor replaces any binaries. The WASM
adapter itself uses Zed's executable lookup and cannot run this Node.js check.

### Build

```sh
cargo xtask check      # metadata, workspace tests, LSP and project smoke tests and release WASM
cargo xtask queries    # compile all Zed queries against pinned grammars
cargo xtask bench      # JSON-RPC timings
# Optional external tools on PATH
cargo xtask lint iverilog demo/blink.v
cargo xtask lint verilator demo/blink.v
# Build native release binaries and copy the extension to extension.wasm
./scripts/build.sh
```

### Updating the BSV parser

The BSV grammar and the native language server come from the same revision of [One HDL Core](https://github.com/Chaleyu/one-hdl-core). Update the core submodule and the `[grammars.bsv]` commit together. Run `cargo xtask check` and `cargo xtask queries` before committing.

When migrating an existing development installation, move the old generated
`grammars/bsv` checkout and `grammars/bsv.wasm` aside before rebuilding in Zed.
Zed checks that the cached checkout's origin matches the manifest.

### Install as a dev extension

1. Open Zed.
2. Run `zed: install dev extension` from the command palette.
3. Select this directory.
4. Open a `.v`, `.sv`, `.bsv`, `.vhd`, `.vhdl`, `.tcl`, or `.xdc` file.

If the **Verilog** extension is installed, disable it while testing; both extensions
register the `verible` and `slang` language-server IDs.

Zed builds the Rust/WASM part during dev-extension installation. **Both `cargo` and
`rustc`** must be on the login-shell `PATH` that Zed sees; installing Rust via rustup
normally takes care of this. If installation fails with
`running rustc: No such file or directory`, add the toolchain's `bin` directory to your
shell startup file, restart Zed, and retry.

If you build manually, the artifact is at
`target/wasm32-wasip2/debug/one_hdl.wasm` (or `release/` with `--release`).

If you move the checkout and Zed reports missing snippets or a missing
`extension.wasm`, check where the installed development extension points.
Reinstall the dev extension from the new checkout to refresh the link.

Build the two native servers as shown above. The extension looks them up on PATH.
The external Verilog servers are downloaded on first use when absent from `PATH`.
Downloads go through GitHub and require the `download_file` capability declared in
`extension.toml`; the default Zed capability settings allow it.

## Language servers

| Server | Default | Main capabilities |
|---|---|---|
| `verible` | Yes | Formatting (full/range), diagnostics, definitions, references, symbols, rename, hover |
| `slang` | Yes | Completion, hover, definitions, references, diagnostics |
| `veridian` | Opt-in | Alternative SystemVerilog language server |
| `svls` | Opt-in | Alternative SystemVerilog language server |
| `one-hdl` | Yes | Module navigation, instance generation, port completion, hierarchy and syntax diagnostics |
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

## One HDL for Verilog and SystemVerilog

Use the native binaries from [Quick start](#quick-start).
Replace `zen-hdl` with `one-hdl` in existing language server lists and LSP settings. To prioritize it for structural navigation, use these settings.

```json
{
  "languages": {
    "Verilog": { "language_servers": ["one-hdl", "..."] },
    "SystemVerilog": { "language_servers": ["one-hdl", "..."] }
  }
}
```

Core, Slang and Verible can all flag the same syntax error. To isolate the
source of a diagnostic, temporarily set `language_servers` to `["one-hdl"]`
for both languages. Restore the other servers to regain semantic diagnostics
and formatting. See [host verification](docs/implementation.md#082-host-verification).

Open this repository as a folder and open only [top.sv](demo/top.sv). Jump from
the `blink` instance type to its definition in [blink.v](demo/blink.v), search for
`blink` in workspace symbols, or inspect incoming and outgoing
instances with LSP call hierarchy. Module completion inserts a template with
same-name parameters and signals. Review those names in the enclosing scope.
Type a dot in a connection list to complete unused named ports. On an empty
instance such as `blink #(.WIDTH(8)) u_blink();`, the **Connect ports of u_blink**
action fills only the empty parentheses.

[hdl-core](core/crates/hdl-core) owns incremental parsing, UTF-16 positions, diagnostics
and per-language indexes. [hdl-verilog](core/crates/hdl-verilog) extracts module structure
with tree-sitter-systemverilog 0.3.1, matching the Zed grammar revision.
The two binaries share the [hdl-lsp backend](core/crates/hdl-lsp) in the pinned Core submodule.
The unified binary also accepts BSV documents. The extension retains the existing
`bsv-lsp` entry point for BSV.

### Project diagnostics on save (development)

Use a local M17 `one-hdl-lsp` and a trusted workspace. Make the compilers
available on the server host and export `ONE_HDL_LSP_TOOLS=slang,iverilog,ghdl,bsc`
in the environment used by Zed. Restart Zed after changing the environment.
Choose the compilers in Zed settings. This example selects only the shared
server for HDL to avoid duplicate diagnostics from independent servers.

```json
{
  "languages": {
    "Verilog": { "language_servers": ["one-hdl"] },
    "SystemVerilog": { "language_servers": ["one-hdl"] },
    "VHDL": { "language_servers": ["one-hdl"] },
    "Bluespec SystemVerilog": { "language_servers": ["one-hdl"] }
  },
  "lsp": {
    "one-hdl": {
      "settings": { "projectDiagnostics": ["slang", "iverilog", "ghdl", "bsc"] }
    }
  }
}
```

Only selected and host-allowed tools run on save. The list is empty by default.
`verilator` is also supported. Use Slang and a unique top for multi-library
SV projects. The server reads `files.f` or the configured project input, includes
indexed unsaved buffers and clears stale results on edits. It preserves
syntax diagnostics when replacing compiler results. Use host PATH or absolute
`ONE_HDL_SLANG`, `ONE_HDL_IVERILOG` and `ONE_HDL_VERILATOR` overrides.
This mode runs local tools with host permissions and does not install them.

For VHDL and Bluespec, explicitly select `one-hdl` as above. Keep only one
Bluespec server active. GHDL reads `vhdl.f` in analysis order, with `-work util`
or `-work work` on its own line to switch libraries. BSC reads `bsv.f` and
searches the listed package directories in first-use order. Use a separate
line such as `-D WIDTH=8` for each macro. List one relative source path per
line and save the manifest. Without a list, Core scans that language in
path order. Use PATH or the absolute `ONE_HDL_GHDL` and `ONE_HDL_BSC`
overrides. Both run in temporary directories and skip simulation.

### Mixed HDL hierarchy (development)

Enable `one-hdl` for all source languages as shown above. On an SV module,
VHDL entity or architecture, or BSV module name, use the editor's incoming
or outgoing call hierarchy. Unique structural matches can cross languages.
Reopen the hierarchy after source edits. Compiler permissions are optional.
The [mixed fixture](core/fixtures/mixed) has two paths to a Verilog leaf.

Core detects one root-level Vivado XPR and reads design sources, libraries
and top without invoking Vivado. Save the manifest first. If BSV sources
are missing from the XPR, use `bsv.f`. Without an XPR, Core combines
`files.f`, `vhdl.f` and `bsv.f` or disk discovery. Use
`one-hdl-lsp --design --xpr chip.xpr --target simulation` for an explicit
simulation view, unresolved references and cycle witnesses. Check vendor
IP, port binding and elaboration separately.

The call hierarchy detail includes an interface summary for checked
instances. Run `one-hdl-lsp --check-interfaces` in the workspace root for
all port, direction, width and parameter/generic findings. The CLI checks
saved files. Open buffers participate in the language server's design
query. To verify BSC port tables, include both the synthesized package and
the generated Verilog. See [interface checks and the optional digest baseline](core/README.md#cross-language-interface-checks-development).

### Project indexing

One HDL indexes Verilog and SystemVerilog modules under the local workspace
folders sent by the editor. A root-level `files.f` selects project sources.
Without it the server recursively discovers `.v`, `.vh`, `.vl`, `.sv` and `.svh`
files, skipping hidden entries, symlinks and directories named `build`, `out`,
`target`, `obj_dir`, `node_modules` or `grammars`.

For example, a `files.f` at the root of this repository could contain the following.

```text
# Paths are relative to this list
demo/blink.v
demo/top.sv
```

Nested lists use `-f rtl/blocks.f` or `-F rtl/blocks.f`. Both resolve paths relative
to the containing list. Use double or single quotes for spaces. The reader accepts
`-v file.v`, whitespace-separated paths, and `#` or `//` comments. It records
`+define+`, `+incdir+`, `-D` and `-I` options for the project model. Unsupported
entries produce warnings. Shell variables are never expanded. Each list
is read once, including when lists reference each other. Only regular files inside
the corresponding workspace root are eligible.

To select a different set of lists, add the following to Zed settings. Paths are
relative to each workspace root. Use an empty array to index open buffers only.
Restart the language server after changing initialization options.

```json
{
  "lsp": {
    "one-hdl": {
      "initialization_options": { "fileLists": ["rtl/design.f", "sim/tests.f"] }
    }
  }
}
```

Open buffers override disk snapshots, including for files omitted from a list.
Closing a buffer restores the indexed version or removes an unlisted file.
Clients with dynamic file watching refresh the index on source and `.f` changes.
Restart the server to pick up external changes if the client lacks file watching.
With no local root, indexing is limited to open buffers. BSV keeps its separate
open-document index. Only open files receive syntax diagnostics.

The disk index accepts up to 4,096 sources, 2 MiB per source and 16 MiB total,
plus 128 lists of up to 256 KiB each. Skipped files can generate log warnings.
Resolution is scoped to the current root. Ambiguous structural definitions
remain unresolved. Inspect the file list for duplicate modules.
References cover module types. Hierarchy follows syntactic instances without macro
expansion, generate evaluation or elaboration. Overlapping servers can report
duplicate diagnostics.

## Project evidence in 1.0.0

Run `one-hdl-lsp --project rtl/leaf.sv` in the root to preview saved test
impact. The checkout also supplies **One HDL: Preview saved test impact for
current file** in `.zed/tasks.json`. Use `testImpact.matches` to review the path
to each candidate. If `broaden` is true, run a wider regression. Conditional
macros, dynamic UVM, limits and incomplete inputs can hide dependencies.
No simulator starts from this task. The CLI uses `files.f` or disk discovery,
so custom editor-only lists must be reconciled first.

`sourceDigests` and `referenceCandidates` expose the structural inputs and
instance sites. Use Slang for compiled semantics. Cross-file rename and port
changes remain read-only in Zed until preview, rejection and undo can be
verified there. Existing single-file connection actions are unchanged.

## BSV grammar and LSP

Zed loads [tree-sitter-bsv](core/grammars/tree-sitter-bsv) directly from the
pinned One HDL Core revision. The grammar follows the official BSC language
reference. [hdl-bsv](core/crates/hdl-bsv) provides shared symbols, completions,
hover and definition lookup for `bsv-lsp` and `one-hdl-lsp`.
Use BSC for compilation and simulation.

Verified in Zed 1.31.0: `.bsv` reports **Bluespec SystemVerilog**, highlighting is active,
`bsv-lsp` starts from `PATH`, open-file symbols are returned, and a malformed buffer shows
`Unexpected BSV syntax`. The server's completion, hover, and definition were also checked
with a JSON-RPC smoke test (`tests/smoke.py` in the LSP package).

The grammar is a core-coverage MVP, not a complete implementation of all 299 official BNF
rules. Add constructs with focused examples and parser tests; see `core/grammars/tree-sitter-bsv/README.md`.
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

The extension registers three snippet files in `extension.toml`.

- `snippets/verilog.json` — 14 snippets (`module`, `paramod`, `always`, `assign`, `case`, ...)
- `snippets/systemverilog.json` — 14 snippets (`interface`, `package`, `class`, `always_ff`, `assert`, ...)
- `snippets/scala.json` — 10 Chisel snippets for Scala buffers

Zed uses the first prefix when a snippet defines multiple prefixes. Snippets are triggered
through the normal completion menu; no custom command is required.

## Chisel and SpinalHDL navigation

Install the Scala extension for syntax and Metals. Build the server with
`cargo build --locked --release --manifest-path core/Cargo.toml --bin one-hdl-lsp`.
Check that `core/target/release/one-hdl-lsp --capabilities` reports
`OneHDLEditorMap` version 1. Older 1.0.0 binaries may treat Scala as
Bluespec. Scala support stays opt-in. In a trusted project, replace the
path below with the absolute path to the new binary in your Zed settings.

```json
{
  "lsp": {
    "one-hdl": { "binary": { "path": "/absolute/path/to/one-hdl-lsp" } }
  },
  "languages": {
    "Scala": { "language_servers": ["one-hdl", "metals", "..."] }
  }
}
```

Keep `one-hdl` enabled for Verilog and SystemVerilog too. Use project
symbols, hover, Go to Definition, Find References and completion at
`child.io.` for hardware navigation. Metals continues to handle general
Scala analysis. Remove `one-hdl` from the Scala list before reverting to an
older server.

For **Go to Implementation** in either direction, record the Scala inputs
and generated output immediately after a successful build from the project
root. Chisel needs CIRCT source comments. SpinalHDL needs
`SpinalConfig().withLineComment`. For example, after the Chisel demo task
run the following from this repository.

```sh
one-hdl-lsp --source-map target/chisel/Counter.sv demo/chisel/Counter.scala > .onehdl-map.json.tmp &&
  mv .onehdl-map.json.tmp .onehdl-map.json
```

For SpinalHDL the arguments might be `rtl/Top.v Counter.scala Top.scala`.
Pass additional groups in the same invocation to retain other outputs.
List all Scala inputs for each output, including each split CIRCT file.
SpinalHDL's `// @ Counter.scala l13` resolves within that output's verified
inputs even if another sbt subproject has its own `Counter.scala`.
Repeated records for the same output share one input set. If two inputs
still match, the generator must provide a more specific path.
Use **Go to Implementation** on a mapped Scala assignment or the annotated
RTL line. Hash mismatches, missing comments or ambiguous paths suppress
the jump. Refresh the record only after regenerating the RTL.

When a line maps to more than one file, Zed shows the matches in a
[multibuffer](https://zed.dev/docs/multibuffers). On macOS, use **⌘↓** or
**⌘↑** to move between excerpts. Place the cursor on the highlighted
assignment, then press **⌥Enter** (Open Excerpts) to open that file.
Go to Implementation there takes you back to Scala. A single excerpt
can contain several nearby matches in the same file.

## Chisel and ChipSel

Use the [Scala extension](https://github.com/scalameta/metals-zed) for Scala syntax
and Metals. One HDL adds snippets to [Scala buffers](https://zed.dev/docs/extensions/snippets)
without registering a Scala grammar or file suffix. These snippets
insert Chisel 7 code in any Scala buffer. For ChipSel projects, use them only where
the Chisel API is available.

In a file with `import chisel3._`, type `chisel` and open completions. Use Tab to move
between fields. The instance template expects a child with an `io.in` port.

| Prefix | Inserts |
|---|---|
| `chiselmod`, `chiselio`, `chiselbundle` | Parameterized module, IO declaration, bundle |
| `chiselreg`, `chiselnext`, `chiselwire` | Reset register, pipeline stage, default wire |
| `chiselmux`, `chiselwhen`, `chiselvec` | Multiplexer, conditional assignment, vector |
| `chiselinst` | Child instance and input connection |

### Generate and check a counter

Open [Counter.scala](demo/chisel/Counter.scala) in this repository. With Java 17,
Scala CLI and Verilator available, run **Chisel: Generate Counter.sv** followed by
**Chisel: Lint Counter.sv with Verilator** from Zed's [task picker](https://zed.dev/docs/tasks).
These [project tasks](.zed/tasks.json) are local to this checkout. The first run
downloads Scala, Chisel and the FIRRTL compiler. Open `target/chisel/Counter.sv`
to inspect the generated hardware. The equivalent terminal commands and the optional
snippet compilation check are below.

```sh
scala-cli run demo/chisel/Counter.scala --server=false -- --target-dir target/chisel
cargo xtask lint verilator target/chisel/Counter.sv
node scripts/check-chisel.mjs
```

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

Scala files remain under the Scala extension. See [Chisel and ChipSel](#chisel-and-chipsel)
for complementary snippets and the example workflow.

- [Implementation notes](docs/implementation.md)
- [Feasibility framework](docs/feasibility-framework.zh-CN.md)
- [Feature inventory](docs/feature-inventory.zh-CN.md)
- [Zed capability boundary](docs/zed-capability-boundary.zh-CN.md)
- [Command feasibility matrix](docs/command-feasibility.csv)

## Zed integration check

For 0.8.2 see the [isolated host results](docs/implementation.md#082-host-verification)
for `one-hdl` alone and alongside Slang and Verible.

Before the rename, the macOS integration check used Zed 1.32.0 with copies of the demo files and
`zen-hdl` as the only Verilog and SystemVerilog server in the test project.
Zed registered all six HDL and constraint languages, kept Scala with the Scala
extension, and indexed all three snippet files. The LSP trace showed document opens
for `blink.v`, `top.sv`, and `test.bsv`. Appending `module broken(` to the latter
two files produced one syntax diagnostic each. Undoing the edit cleared both.
These checks cover registration and LSP traffic. Snippet expansion and task selection
in the editor still need a UI check.

## Development checks

Use Python 3.11+ for the query check. Missing non-BSV grammar checkouts are fetched at the pinned revisions.


```sh
cargo xtask check      # manifest, Rust tests, Core LSP smoke tests and WASM build
cargo xtask queries
cargo xtask bench
```

The tests do not download language-server releases. `tests/manifest.rs` checks the
manifest, language configs, all three snippet files, and safe binary paths.

## Acknowledgments

Thanks to the contributors of
[someone13574/zed-verilog-extension](https://github.com/someone13574/zed-verilog-extension)
for the language server download code and the Verilog and SystemVerilog Tree-sitter
queries adapted for One HDL. Thanks also to the [One HDL for VS Code](https://github.com/Chaleyu/vscode-one-hdl)
contributors for the Verilog and SystemVerilog snippets (MIT).

## License

One HDL is available under the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE)
license unless otherwise noted. The [BSV grammar](core/grammars/tree-sitter-bsv),
[BSV analysis library](core/crates/hdl-bsv),
[HDL core](core/crates/hdl-core), and [language server package](core/crates) use the MIT
license. See [COPYRIGHT](COPYRIGHT) and [NOTICE.md](NOTICE.md) for attribution details.
