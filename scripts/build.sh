#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

node scripts/verify.mjs
native=(cargo build --manifest-path core/Cargo.toml --locked --release --bins)
if [[ "$(uname -s)" == Darwin ]]; then
  # Use the platform strip tool, as in core/scripts/build.py.
  CARGO_PROFILE_RELEASE_STRIP=none "${native[@]}"
  for name in bsv-lsp one-hdl-lsp; do
    strip -x "${CARGO_TARGET_DIR:-core/target}/release/$name"
  done
else
  "${native[@]}"
fi
native_dir="$(cd "${CARGO_TARGET_DIR:-core/target}/release" && pwd)"
PATH="$native_dir:$PATH" node scripts/check-servers.mjs
cargo build --locked --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/one_hdl.wasm extension.wasm

echo "built extension.wasm"
