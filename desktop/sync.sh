#!/usr/bin/env bash
# Sync the single-file game (repo-root index.html) into desktop/dist/,
# which is what Tauri bundles (build.frontendDist = ../dist).
# Usage:  bash desktop/sync.sh        (from anywhere)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$SCRIPT_DIR/../index.html"
DEST_DIR="$SCRIPT_DIR/dist"

if [[ ! -f "$SRC" ]]; then
  echo "error: game file not found: $SRC" >&2
  exit 1
fi

mkdir -p "$DEST_DIR"
cp "$SRC" "$DEST_DIR/index.html"
echo "synced: $SRC -> $DEST_DIR/index.html ($(wc -c < "$DEST_DIR/index.html" | tr -d ' ') bytes)"
