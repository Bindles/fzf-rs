# fzf-rs

A Rust port of [fzf](https://github.com/junegunn/fzf) **v0.76.0**: the command-line
fuzzy finder.

The core matching engine is ported line by line from the Go source and is
checked against the Go binary with a differential test matrix. The current
release focuses on `--filter` parity (the non-interactive filter mode); the
interactive picker is a small built-in terminal UI.

- Catalog: [`../CATALOG.md`](../CATALOG.md) (rank #8, Wave 1)
- Spec: [`docs/SPEC.md`](docs/SPEC.md)
- Parity record: [`PARITY.md`](PARITY.md)

## Build, run, test

```sh
cargo build --release
./target/release/fzf --filter=foo < list.txt
cargo test
```

Parity against the Go oracle:

```sh
scripts/fetch-oracle.sh          # clones v0.76.0 and builds the Go binary (needs Go)
ORACLE_BIN="$PWD/oracle/fzf" cargo test
scripts/run-parity.sh            # wide Python matrix, 4000+ cases (needs python3)
```

The golden CLI tests in `tests/cli_parity.rs` always run. The oracle test in
`tests/parity_oracle.rs` runs only when `ORACLE_BIN` is set.

## What works

| Area | Status |
|---|---|
| `--filter=QUERY` / `-f QUERY` incl. `-fQUERY` | done |
| Fuzzy V2 (Smith-Waterman DP with backtrace) and `--algo=v1` | done |
| Exact (`-e`), extended syntax (`'`, `^`, `$`, `!`, `'x'`, `a \| b`, `\ ` escape) | done |
| `+x` / `--no-extended`, `-i`, `+i`, `--smart-case`, `--literal` | done |
| `--scheme=default\|path\|history`, `--tiebreak=length,chunk,pathname,begin,end,index` | done |
| `--no-sort`, `--tac`, `--tail=N`, `--header-lines=N` | done |
| `--read0`, `--print0`, `--print-query` | done |
| Unicode normalization (`--normalize`, NFC/NFD keywords, Latin fold table) | done |
| `--help`, `--man`, `--bash`, `--zsh`, `--fish`, `--nushell` (byte-identical assets) | done |
| Error messages and exit codes for the search options above | done (see PARITY.md) |
| Minimal interactive picker (type, Backspace, Ctrl-U/W, arrows, Enter, Esc, `-m` Tab) | partial |
| `--nth`, `--with-nth`, `--accept-nth`, `-d/--delimiter`, `--ansi`, `--id-nth` | not ported (rejected with an explicit error) |
| `--bind`, `--preview`, `--expect`, `--listen`, file walker, `FZF_DEFAULT_OPTS` | not ported (accepted/ignored or rejected) |

## Source layout

| Path | Content |
|---|---|
| `src/algo.rs` | Fuzzy V2, Fuzzy V1, exact/prefix/suffix/equal matchers, bonus table |
| `src/normalize_table.rs` | Latin fold table generated from upstream `normalize.go` |
| `src/pattern.rs` | `BuildPattern`, `parseTerms`, extended term matching |
| `src/result.rs` | ranking points, `--tiebreak` and `--scheme` parsing |
| `src/options.rs` | CLI parser, option defaults |
| `src/options_table.rs` | option/argument table generated from `--help` |
| `src/engine.rs` | item splitting, `--filter` pipeline, `--tail` |
| `src/tui.rs` | minimal crossterm picker |
| `assets/` | `--help`, man page and shell integration output from v0.76.0 |
| `tests/cli_parity.rs` | golden tests against captured oracle output |
| `tests/parity_oracle.rs` | oracle smoke matrix (needs `ORACLE_BIN`) |
| `tests/fixtures/parity_check.py` | wide differential matrix (incl. randomized fuzz) |
