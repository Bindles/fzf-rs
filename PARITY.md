# Parity record: fzf-rs vs Go fzf v0.76.0

Oracle: Go fzf built from tag `v0.76.0`
(`go build -ldflags "-s -w"`, reports `0.76 (devel)`). Rust: 1.100.1,
Windows amd64. Algorithm references: `src/algo/algo.go`, `src/algo/normalize.go`,
`src/pattern.go`, `src/result.go`, `src/options.go` of the tag.

## Verified

`python tests/fixtures/parity_check.py <rust-fzf> <oracle-fzf>` reports
**ALL PASS** for **4,067 cases**. Each case compares exit code, stdout bytes
and stderr bytes.

1. **Fixed matrix (3,557 cases)** - 138-line corpus (paths, camelCase, snake/kebab,
   delimiters, leading/trailing spaces, empty line, tabs, Unicode incl. accents,
   CJK, fullwidth, long repeated lines, flags, key=value lines) x 37 option sets x
   85 queries. Option sets cover `--algo=v1`, `-e`, `+x`, `-i`, `+i`, `--literal`,
   `--scheme=default|path|history`, every `--tiebreak` criterion and several pairs,
   `--no-sort`, `--tac`, `--header-lines`, `--tail`, `--print-query`, `--print0`,
   and combinations. Queries cover plain fuzzy, multi-term AND, `|` OR, inverse,
   prefix/suffix/equal, boundary-exact `'foo'`, escaped spaces, case modes, IDN,
   punctuation. Plus NUL-delimited `--read0` runs and CLI error/exit checks.
2. **Randomized differential fuzz (350 cases)** - seeded corpus and query
   generator (same seed each run), random option sets from the list above.
3. **Long input sweep (160 cases)** - lines of 1,400-3,000 runes against pattern
   lengths 1..130, which exercises the upstream fallback from V2 to V1 when
   `N*M > 102400` (int16 slab) and when the pattern is longer than 1,000 runes.
4. **Committed golden tests** - 31 `--filter` cases captured from the oracle
   (`tests/fixtures/golden/`), run without any Go tooling by `cargo test`.
5. **Informational output** - `--help`, `-h`, `--bash`, `--zsh`, `--fish`,
   `--nushell`, `--man` are byte-identical to the oracle (captured assets).
6. **CLI errors** - `unknown option: X`, `query string required`,
   `invalid algorithm (expected: v1 or v2)`,
   `invalid scoring scheme: X (expected: default|path|history)`,
   `invalid sort criterion: X`, `index should be the last criterion`,
   exit code 2, empty stdout.
7. **In-Rust oracle smoke matrix** - `tests/parity_oracle.rs` (21 option sets x
   32 queries) runs with `ORACLE_BIN=... cargo test`.
8. **Unit tests** - scheme/tiebreak parsing, Latin normalize fold, exact match,
   V1/V2 agreement, filter pipeline (`cargo test`: 8 lib + 5 CLI + 1 oracle).

## Deliberate differences

- **`--version`**: upstream prints `0.76 (devel)` for a source build (release
  builds print `0.76.0 (<commit>)`). This port prints `0.76.0 (rust)`.
- **Scores** use `i32` inside the DP instead of Go's `int16`. Values are equal
  for all tested inputs; a synthetic score above 32767 (pattern of ~900
  boundary-bonus runes) would saturate differently. Not reachable in the
  parity matrix.
- **Phase-1 prefilter skipped**: upstream scans for the first/last pattern
  characters before the DP; this port always runs the DP over the whole item.
  The DP result (score, end, backtraced start) is identical; only speed
  differs. Items shorter than the pattern and non-matches are cheap anyway.
- **Unicode tables**: `char::is_lowercase/is_uppercase/is_numeric/is_alphabetic/
  is_whitespace` (Rust std) approximate Go's `unicode.Is*` categories for
  non-ASCII runes. ASCII behaviour is exact. Case lowering uses the simple
  one-rune mapping (`char::to_lowercase().next()`), matching Go's
  `unicode.ToLower`.
- **Byte-mode fast paths** (single/two-character ASCII patterns) are not
  special-cased; the general DP gives the same results (checked by the fuzz
  cases with 1- and 2-character queries).
- **`--tail`** keeps the last N items before matching (upstream applies the
  same tail trim when the reader stops after the cap).
- **Non-UTF-8 bytes**: items are matched as lossy UTF-8 (`U+FFFD` replacement)
  and printed as the original bytes. Upstream converts through Go runes with
  the same replacement character; output of raw bytes without ANSI is kept.

## Not ported yet (explicitly rejected or documented no-ops)

These are the gaps against a 10/10 port. The search pipeline above does not
depend on them.

| Feature | Current behavior |
|---|---|
| `--nth`, `--with-nth`, `--accept-nth`, `-d/--delimiter`, `--ansi`, `--id-nth`, `--freeze-left/right` | Error `option X is not supported by fzf-rs yet (see PARITY.md)`, exit 2 |
| `--listen` | Same explicit error |
| `--bind`, `--walker`, `--walker-root`, `--walker-skip` | Value consumed, then the same explicit error |
| `--bind` without start:reload... | (see above; no keymap engine yet) |
| `--preview`, layout/colour/height/popup options and other display flags | Parsed and accepted; no effect in this port (filter output is unaffected upstream too) |
| `--expect` | Parsed; not printed as an event line in interactive mode |
| `--select-1`, `--exit-0` | Implemented for non-interactive start (single match / empty list); interactive timing loop not replicated |
| Interactive mode | Minimal picker: query typing, Backspace, Ctrl-U/W, Up/Down/Ctrl-P/Ctrl-N, PageUp/PageDown, Enter, Esc/Ctrl-C (130), Tab/BackTab multi-select with `-m`, optional `--query`. No preview, actions, history, colours, ANSI, mouse, resize redraw ergonomics |
| File walker / `FZF_DEFAULT_COMMAND` / `FZF_DEFAULT_OPTS` | Not implemented: input must come from stdin |

## Scoring / tiebreak notes verified by the matrix

- Empty pattern (and patterns with only inverse terms) are "not sortable"
  upstream; results stay in input order (reversed for `--tac`).
- `--tiebreak=index` sets the criteria to `[score]` only; ties fall back to
  input index.
- `--tiebreak=chunk` and `pathname` request accurate match starts from the V2
  backtrace; `begin`/`end`/`pathname` change the scan direction (`forward=false`
  for `end`/`pathname`), which V1, V2 and exact matching honour.
- `--scheme=path` changes boundary bonuses, delimiter set (Windows `\/`) and
  initial char class, adds `pathname` and `length` criteria.
- With `-e`, `'` flips a term back to fuzzy, and `+x` disables extended syntax
  entirely (empty query sorts by length because non-extended patterns stay
  sortable).
