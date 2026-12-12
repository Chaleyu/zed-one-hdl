#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

node scripts/verify.mjs
cargo build --manifest-path bsv-lsp/Cargo.toml --locked --release
cargo build --locked --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/zen_verilog.wasm extension.wasm

echo "built extension.wasm"
