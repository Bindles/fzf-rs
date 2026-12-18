# 08 · fzf — port spec

> Copied from the catalog spec `docs/specs/08-fzf.md` in
> `C:\project\Port\Go` (see `../CATALOG.md`, rank #8, Wave 1).
> The implementation record is in `../PARITY.md`.

# 08 · fzf

| Field | Value |
|---|---|
| Rank | #8 of 50 · 84,932 stars · 17 Dec 2026 |
| Upstream | https://github.com/junegunn/fzf |
| License | MIT (permissive) |
| Upstream release | v0.76.0 |
| Go module | `github.com/junegunn/fzf` · go 1.23.0 |
| Category | CLI fuzzy finder / terminal toolkit |
| Port folder | `C:\project\Port\Go\fzf-rs` · own git repo |
| Cargo package / binaries | `fzf-rs` / `fzf` |
| Wave | 1 |
| Effort | M |

## What it is

fzf is a general-purpose command-line fuzzy finder and interactive terminal
toolkit. It reads a list of lines from stdin (or walks files), shows an
interactive picker with fuzzy or extended search syntax, supports a preview
window, multi-select, key bindings with actions, popup/height layouts, and
an event-driven `--listen` control mode. It also ships shell integration
(bash, zsh, fish, nushell), a Neovim plugin and completion.

## Upstream surface to match

### CLI

- `fzf` interactive picker (stdin -> stdout); `--filter QUERY` non-interactive
  mode; `--version`; `--help`; `--man` (built-in man page); `--bash`,
  `--zsh`, `--fish`, `--nushell` (print shell integration scripts);
  `--listen[=ADDR]` (HTTP control server); `--tmux` (popup via tmux).
- Option inventory from `fzf --help` (v0.76.0), including:
  - Search: `-x/--extended`, `-e/--exact`, `--literal`, `--scheme`,
    `--algo` (`v1`, `v2`), `--nth`, `--with-nth`, `--delimiter`,
    `--no-sort`, `--tac`, `--tiebreak`, `--case` (`smart`, `ignore`, `respect`),
    `--smart-case`, `--normalize`.
  - Input/output: `--read0`, `--print0`, `--print-query`, `--expect`,
    `--accept-nth`, `--select-1`/`-1`, `--exit-0`/`-0`, `--sync`,
    `--no-clear`, `--no-multi`/`-m`/`--multi`.
  - Display: `--height`, `--layout`, `--reverse`, `--border*`,
    `--preview`, `--preview-window`, `--popup`, `--tmux`, `--ansi`,
    `--color`, `--style` (full/default/minimal), `--info`, `--header`,
    `--header-lines`, `--header-first`, `--prompt`, `--pointer`, `--marker`,
    `--separator`, `--scrollbar`, `--ellipsis`, `--margin`, `--padding`,
    `--tabstop`, `--no-unicode`, `--wrap`, `--keep-right`, `--hscroll-off`,
    `--scroll-off`, `--list-border`, `--input-border`, `--header-border`,
    `--border-label`, `--list-label`, `--preview-label`, `--no-mouse`,
    `--track`, `--cycle`, `--jump-labels`, `--gap`, `--gutter`, `--bold`,
    `--black`, `--no-bold` etc.
  - Binding/behavior: `--bind` (comma-separated key:action list),
    `--multi`, `--toggle-sort`, `--disabled`, `--no-input` (if present),
    `--no-info`, `--ambidouble` (Windows).
  - Preview: `--preview` command template, `--preview-window` options
    (`up`/`down`/`left`/`right`, size, `border-*`, `wrap`, `follow`, `cycle`,
    `hidden`, `nohidden`, `wrap`, `nowrap`), `{1}`, `{2}`, `{q}`, `{n}`,
    `{+}`, `{+n}` placeholders.
  - Walkers: `--walker` (`file`, `dir`, `fifo`, `git-files`, etc.),
    `--walker-root`, `--walker-skip`, `--walker-bin`, legacy
    `FZF_DEFAULT_COMMAND` use.
- Environment variables: `FZF_DEFAULT_COMMAND`, `FZF_DEFAULT_OPTS`,
  `FZF_DEFAULT_OPTS_FILE`, `SHELL`, `FZF_TMUX_OPTS`, `FZF_TMUX`,
  `FZF_CTRL_T_COMMAND`, `FZF_CTRL_T_OPTS`, `FZF_ALT_C_COMMAND`,
  `FZF_ALT_C_OPTS`, `FZF_CTRL_R_OPTS`, `NO_COLOR`, `TERM`,
  `FZF_PREVIEW_ADVANCED_COMMAND` (verify list from `--man`).
- Action engine (`--bind` / `--listen`): `up`, `down`, `page-up`, `page-down`,
  `first`, `last`, `accept`, `abort`, `cancel`, `toggle`, `toggle-all`,
  `toggle+up`, `backward-delete-char`, `kill-line`, `clear-query`,
  `change-query`, `change-prompt`, `change-nth`, `change-header`,
  `reload`, `change-border-label`, `change-preview`, `change-preview-window`,
  `toggle-preview`, `refresh-preview`, `preview-up/down`, `execute`,
  `execute-silent`, `become`, `print-query`, `select`, `deselect`,
  `select-all`, `deselect-all`, `ignore`, `put`, `transform`,
  `transform-query`, `unbind`, `track` (exact list from man page).
- `--listen` protocol: HTTP endpoints (for example `POST /` with action in
  body, `/status`), response text; localhost only by default.

### Search syntax and matching

- Basic fuzzy matching: forward scan, backward scan, sort scoring,
  tiebreaks (`length`, `chunk`, `begin`, `end`, `index`), match positions
  for highlighting.
- Extended mode: `'exact`, `^prefix`, `suffix$`, `^prefix suffix$`, `!inverse`,
  `|` OR groups, escaping, multi-term AND semantics.
- `--nth`/`--with-nth` token expressions (`1..3`, `-1`, `..2`, `2..`), with
  delimiter regex; ANSI escape stripping and preserving when `--ansi`.

### Shell integration and UI

- Integration scripts output by `--bash/--zsh/--fish/--nushell`; key
  bindings CTRL-T (files), CTRL-R (history), ALT-C (cd); completion
  (fzf --bash completion for custom lists).
- Layout modes: default full screen (alternate screen), `--height` inline,
  `--tmux` popup, `--popup` in tmux/Zellij.
- Preview window with pty or pipe execution, scrolling, wrap, border;
  preview command output updated on cursor/query change (debounced).

## Parity requirements

1. Matching and ordering: for a corpus of queries/lists, `--filter` output
   (order, scores, matched positions via `--with-nth ... --bind` or `--listen`
   status) is identical to upstream with both algorithms (`v1`, `v2`) and all
   schemes. This is the core test suite.
2. Option parsing: all flags, aliases, defaults, deprecated spellings,
   invalid option error messages and exit codes match; options layered as
   defaults <- `FZF_DEFAULT_OPTS_FILE` <- `FZF_DEFAULT_OPTS` <- CLI in the
   same precedence and order.
3. Interactive behavior: key handling and action engine produce the same
   resulting selection, query, prompt, preview and exit code for scripted
   terminal sessions (PTY harness with vt100 snapshot comparison).
4. Shell scripts: `--bash`, `--zsh`, `--fish`, `--nushell` output is
   byte-identical to upstream v0.76.0 (they are versioned assets).
5. `--listen`: same routes, methods, response bodies, and action execution.
6. Preview: same command template expansion (`{}`, `{1}`, `{q}`, `{n}`,
   `{+}`, `{+n}` shell quoting), same pane geometry rules, same refresh
   triggers. Content timing may differ slightly but must settle to identical
   output.
7. Windows and Unix behavior: native Windows path handling (backslash,
   console mode) and Unix tty behavior both tested.

## Deliberate limits

- Exact frame-by-frame rendering timing is not a parity target; final screen
  state after each input event is.
- `--tmux`/`--popup` integration is tested inside tmux/Zellij in a Linux CI
  job; it degrades to the documented non-tmux mode elsewhere, like upstream.
- Neovim plugin code (`fzf.vim` ecosystem) is not part of this repo and not
  ported.

## Rust design

- Crates/modules:
  - `cli` (clap-style but hand-written parser for exact error text and
    precedence: options, env, file), `options` (all option defaults),
  - `matcher` (`FuzzyMatchV1`, `FuzzyMatchV2` with the same scoring
    constants, `nth` tokens, extended query parser, ANSI tokenizer),
  - `reader` (chunked stdin reader with `--read0`, `--tac`, header lines,
    channel coalescing, walkers via `ignore`/`walkdir` and git),
  - `core` (event loop, state, action engine, result list, multi-select),
  - `tui` (terminal setup via `crossterm`, alternatescreen, layout, borders,
    colors 16/256/truecolor, `ratatui` or custom cell buffer),
  - `preview` (command template, pty via `portable-pty` and pipe fallback,
    scroll state, debounce),
  - `server` (`--listen` with axum, parsing action requests),
  - `shell` (generated integration scripts embedded as assets).
- Dependencies: `crossterm`, `portable-pty`, `regex`, `unicode-width`,
  `unicode-normalization`, `tokio` (reader/event/select), `axum` (listen
  mode), `serde_json`, `memchr`, `nix`/`windows-sys` for tty details,
  `signal-hook`/`ctrlc`.
- Match loop: single-threaded event loop for UI state with a background
  matcher thread using chunked processing and cancellation; mirror upstream's
  chunk delay behavior through configurable constants.

## Parity verification

- Differential match tests: generate millions of (list, query) pairs, run
  Go fzf with `--filter` and Rust fzf, compare stdout bytes. Also compare
  match positions via the `--listen` status endpoint or a hidden debug dump
  that mirrors upstream.
- Option round-trip: parser dump compared against upstream's option struct
  (JSON dump mode in test build).
- PTY script tests: send keys, read screen, compare snapshots and exit code.
- Asset checksums for shell scripts and `--man` output.
- Fuzz option strings; compare error message and exit code.

## Milestones

| Milestone | Content | Gate |
|---|---|---|
| M1 | Option parser + `--filter` with V1/V2 matcher + extended syntax | Differential match corpus passes |
| M2 | Event loop, TUI rendering, multi-select, query editing, key default bindings | PTY basic-session tests |
| M3 | Action engine + `--bind` + `--expect` + `--listen` | Action script tests |
| M4 | Preview window, layout/height/popup, colors, borders, style | PTY preview tests |
| M5 | Walker modes, shell integration scripts, completion, `--man`, Windows console | Script + Windows tests |
| M6 | Performance pass (millions of lines) and memory parity | Benchmark within 1.2x of Go |

## Risks

- Exact matching order/scoring is subtle (tiebreaks, normalization, nth).
  Differential testing from the first commit is mandatory.
- Terminal edge cases (resize, SIGWINCH, Windows VT input) take time.
  Keep TUI logic free of global state for testability.

## References

- Repo: https://github.com/junegunn/fzf
- Man page: `fzf --man` or repo `man/man1/fzf.1`
- Advanced usage: https://github.com/junegunn/fzf/wiki
