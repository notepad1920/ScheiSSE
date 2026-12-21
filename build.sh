#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC_DIR="$ROOT/source"
DRV_DIR="$ROOT/driver"
INST_DIR="$ROOT/installer"

cd "$SRC_DIR"
cargo build --release

mkdir -p "$DRV_DIR" "$INST_DIR"

cp -f "$SRC_DIR/target/release/scheisse.dll" "$DRV_DIR/scheisse.sys"
cp -f "$DRV_DIR/scheisse.sys" "$INST_DIR/scheisse.sys"
cp -f "$ROOT/COPYING" "$ROOT/COPYING.LESSER" "$INST_DIR/"

rm -f "$ROOT/ScheiSSE.zip"
(cd "$INST_DIR" && zip -r "$ROOT/ScheiSSE.zip" .)
