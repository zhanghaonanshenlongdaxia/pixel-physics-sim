#!/usr/bin/env bash
# Build the GDExtension DLL and copy it to the Godot addons folder.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
export PATH="$USERPROFILE/.cargo/bin:$PATH"

CARGO_MANIFEST="$SCRIPT_DIR/Cargo.toml"
SRC_DLL="$SCRIPT_DIR/target/x86_64-pc-windows-gnu/debug/pixelsim.dll"
DST_DLL="$SCRIPT_DIR/../addons/pixelsim/bin/libpixelsim.windows.x86_64.debug.dll"

echo "Building pixelsim GDExtension..."
cargo build --manifest-path "$CARGO_MANIFEST" -p pixelsim

mkdir -p "$(dirname "$DST_DLL")"
cp "$SRC_DLL" "$DST_DLL"

echo "Copied DLL to: $DST_DLL"
