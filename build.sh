#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  echo "Error: Rust (rustc and cargo) is required to build raye-browser-gpu-fix." >&2
  echo "Install it via rustup (https://rustup.rs) or your Linux package manager." >&2
  exit 1
fi

echo "Building raye-browser-gpu-fix (release)..."
cargo build --release

BIN_PATH="target/release/raye-browser-gpu-fix"
if [[ ! -f "$BIN_PATH" ]]; then
  echo "Error: Expected binary not found at $BIN_PATH" >&2
  exit 1
fi

echo "Build succeeded: $(pwd)/$BIN_PATH"

if [[ "${1:-}" == "--install" ]]; then
  mkdir -p "$HOME/.local/bin"
  cp "$BIN_PATH" "$HOME/.local/bin/raye-browser-gpu-fix"
  chmod +x "$HOME/.local/bin/raye-browser-gpu-fix"
  echo "Installed to $HOME/.local/bin/raye-browser-gpu-fix"
fi
