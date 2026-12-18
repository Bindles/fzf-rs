#!/usr/bin/env bash
# Build the pinned Go fzf v0.76.0 binary that the parity tests compare against.
# Requires git and Go. Output: $ORACLE_DIR/fzf (or fzf.exe on Windows).
set -euo pipefail

VERSION="v0.76.0"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ORACLE_DIR="${ORACLE_DIR:-$ROOT/oracle}"
SRC_DIR="$ORACLE_DIR/src"

mkdir -p "$ORACLE_DIR"
if [ ! -d "$SRC_DIR/.git" ]; then
  git clone --depth 1 --branch "$VERSION" https://github.com/junegunn/fzf.git "$SRC_DIR"
fi

BIN="$ORACLE_DIR/fzf"
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) BIN="$ORACLE_DIR/fzf.exe" ;;
esac

(cd "$SRC_DIR" && go build -ldflags "-s -w" -o "$BIN" .)
echo "Oracle built: $BIN"
echo "Run: ORACLE_BIN=\"$BIN\" scripts/run-parity.sh"
