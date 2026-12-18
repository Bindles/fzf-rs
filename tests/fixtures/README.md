# Test fixtures

- `corpus.txt` - 19-line input used by `tests/cli_parity.rs`.
- `golden/<case>.out`, `golden/<case>.code` - stdout bytes and exit code
  captured from Go fzf v0.76.0 for 31 `--filter` cases (see `CASES` in
  `tests/cli_parity.rs`). Stderr was empty in all cases.
- `parity_check.py` - wide differential matrix (3,557 fixed + 350 randomized +
  160 long-input cases, plus NUL-delimited and CLI checks). Usage:
  `python parity_check.py <rust-fzf> <oracle-fzf> [work-dir]`.
  Exit code 0 and `RESULT: ALL PASS` when all cases match.

## How the golden files were made

```sh
git clone --depth 1 --branch v0.76.0 https://github.com/junegunn/fzf.git
(cd fzf && go build -ldflags "-s -w" -o fzf .)
# run each case as: fzf <opts> --filter=<query> < corpus.txt
# save stdout to golden/<case>.out and the exit code to golden/<case>.code
```

In `tests/cli_parity.rs` the Rust binary is run with the same options and the
same corpus; stdout bytes and exit code must match.
