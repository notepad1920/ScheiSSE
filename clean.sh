#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

rm -rf "$ROOT/source/target"
rm -f "$ROOT/driver/scheisse.sys"
rm -f "$ROOT/installer/scheisse.sys"
rm -f "$ROOT/installer/COPYING" "$ROOT/installer/COPYING.LESSER"
rm -f "$ROOT/ScheiSSE.zip"
