//! fzf-rs: a Rust port of fzf v0.76.0.
//!
//! Library layout mirrors the upstream Go packages that were ported:
//! - [`algo`]: scoring and match functions (V2 DP, V1 greedy, exact, prefix, suffix, equal)
//! - [`pattern`]: extended-search syntax and term matching
//! - [`result`]: ranking points and `--tiebreak` / `--scheme` parsing
//! - [`options`]: command line parsing
//! - [`engine`]: `--filter` pipeline and item splitting
//! - [`tui`]: minimal interactive picker

pub mod algo;
pub mod engine;
pub mod normalize_table;
pub mod options;
pub mod options_table;
pub mod pattern;
pub mod result;
pub mod tui;
