#!/usr/bin/env bash
# Run the parity suite against the Go oracle.
# Requires ORACLE_BIN (see scripts/fetch-oracle.sh) and python3.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
: "${ORACLE_BIN:?set ORACLE_BIN to the Go fzf v0.76.0 binary (scripts/fetch-oracle.sh)}"

cd "$ROOT"
cargo build
ORACLE_BIN="$ORACLE_BIN" cargo test

BIN="$ROOT/target/debug/fzf"
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) BIN="$BIN.exe" ;;
esac

python3 "$ROOT/tests/fixtures/parity_check.py" "$BIN" "$ORACLE_BIN"
