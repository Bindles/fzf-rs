//! Filter and minimal interactive engines.

use crate::algo::Config;
use crate::options::Options;
use crate::pattern::build_pattern;
use crate::result::{compare_ranks, compute_points, Criterion};
use std::io::Write;

#[derive(Clone)]
pub struct Item {
    pub index: usize,
    pub orig: Vec<u8>,
    pub chars: Vec<char>,
}

/// Split raw input into items like the upstream Reader (delimiter is stripped,
/// a trailing CR before LF is removed on Windows for LF-delimited input).
pub fn split_items(data: &[u8], read0: bool) -> Vec<Item> {
    let delim = if read0 { 0u8 } else { b'\n' };
    let trim_cr = cfg!(windows) && !read0;
    let mut items = Vec::new();
    let mut start = 0usize;
    let mut push = |slice: &[u8]| {
        let index = items.len();
        let chars: Vec<char> = String::from_utf8_lossy(slice).chars().collect();
        items.push(Item {
            index,
            orig: slice.to_vec(),
            chars,
        });
    };
    for (pos, &b) in data.iter().enumerate() {
        if b == delim {
            let mut end = pos;
            if trim_cr && end > start && data[end - 1] == b'\r' {
                end -= 1;
            }
            push(&data[start..end]);
            start = pos + 1;
        }
    }
    if start < data.len() {
        push(&data[start..]);
    }
    items
}

pub struct Matcher {
    pub cfg: Config,
    pub opts: Options,
    pub forward: bool,
    pub with_pos: bool,
}

impl Matcher {
    pub fn new(opts: Options, cfg: Config) -> Matcher {
        let mut forward = true;
        let mut with_pos = false;
        for &c in opts.criteria.iter().skip(1).rev() {
            match c {
                Criterion::Chunk => with_pos = true,
                Criterion::End => forward = false,
                Criterion::Begin => forward = true,
                Criterion::Pathname => {
                    with_pos = true;
                    forward = false;
                }
                _ => {}
            }
        }
        Matcher {
            cfg,
            opts,
            forward,
            with_pos,
        }
    }

    /// Evaluate a query. Returns item indices in output order.
    pub fn evaluate(&self, query: &str, items: &[Item]) -> Vec<usize> {
        let effective_query = if self.opts.disabled { "" } else { query };
        let runes: Vec<char> = effective_query.chars().collect();
        let pattern = build_pattern(
            self.opts.fuzzy,
            self.opts.algo,
            self.opts.extended,
            self.opts.case,
            self.opts.normalize,
            self.forward,
            self.with_pos,
            &runes,
        );
        let header = self.opts.header_lines.max(0) as usize;
        if pattern.is_empty() {
            // Pass-through: every non-header item in input order (reversed for --tac).
            let mut all: Vec<usize> = items
                .iter()
                .enumerate()
                .filter(|(_, item)| item.index >= header)
                .map(|(pos, _)| pos)
                .collect();
            if self.opts.tac {
                all.reverse();
            }
            return all;
        }
        // Rows hold (position in `items`, ranking points); the original item index
        // (which survives --tail trimming) is used for the index tiebreak.
        let mut rows: Vec<(usize, [u16; 4])> = Vec::new();
        for (pos, item) in items.iter().enumerate() {
            if item.index < header {
                continue;
            }
            if let Some(outcome) = pattern.match_item(&self.cfg, &item.chars) {
                let points = compute_points(
                    &self.opts.criteria,
                    &item.chars,
                    outcome.score,
                    &outcome.offsets,
                );
                rows.push((pos, points));
            }
        }
        // Upstream: m.sort && pattern.sortable decides whether results are ranked.
        if self.opts.sort && pattern.sortable {
            let tac = self.opts.tac;
            rows.sort_by(|a, b| compare_ranks(a.1, items[a.0].index, b.1, items[b.0].index, tac));
            rows.into_iter().map(|(pos, _)| pos).collect()
        } else {
            if self.opts.tac {
                rows.reverse();
            }
            rows.into_iter().map(|(pos, _)| pos).collect()
        }
    }
}

/// Keep only the last `tail` items (input indices stay unchanged, like upstream).
pub fn apply_tail(items: Vec<Item>, tail: Option<i64>) -> Vec<Item> {
    match tail {
        Some(n) if n > 0 && items.len() > n as usize => items[items.len() - n as usize..].to_vec(),
        _ => items,
    }
}

pub fn write_item(out: &mut dyn Write, bytes: &[u8], print0: bool) -> std::io::Result<()> {
    out.write_all(bytes)?;
    out.write_all(if print0 { b"\0" } else { b"\n" })
}

/// `--filter` mode. Returns the process exit code (0 match, 1 no match).
pub fn run_filter(matcher: &Matcher, query: &str, items: &[Item]) -> i32 {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut found = false;
    let print0 = matcher.opts.print0;
    if matcher.opts.print_query {
        let _ = write_item(&mut out, query.as_bytes(), print0);
    }
    let order = matcher.evaluate(query, items);
    for idx in order {
        let _ = write_item(&mut out, &items[idx].orig, print0);
        found = true;
    }
    let _ = out.flush();
    if found {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::parse;

    fn opts(args: &[&str]) -> Options {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        crate::options::finalize(parse(&args).unwrap(), false)
    }

    fn run(args: &[&str], query: &str, input: &str) -> Vec<String> {
        let o = opts(args);
        let items = split_items(input.as_bytes(), o.read0);
        let items = apply_tail(items, o.tail);
        let scheme = o.scheme.clone().unwrap_or_else(|| "default".to_string());
        let cfg = Config::for_scheme(&scheme).unwrap();
        let m = Matcher::new(o, cfg);
        m.evaluate(query, &items)
            .into_iter()
            .map(|i| String::from_utf8_lossy(&items[i].orig).to_string())
            .collect()
    }

    #[test]
    fn empty_query_matches_all_in_input_order() {
        // Empty pattern is not sortable upstream, so input order is kept.
        let got = run(&["--filter="], "", "bbb\na\ncc\n");
        assert_eq!(got, vec!["bbb", "a", "cc"]);
    }

    #[test]
    fn exact_and_extended() {
        assert_eq!(
            run(&["-e"], "foo", "foo\nbar\nfoobar\n"),
            vec!["foo", "foobar"]
        );
        assert_eq!(run(&[], "x", "foo\nxfoo\nbarx\n"), vec!["xfoo", "barx"]);
        assert_eq!(run(&[], "^foo$", "foo\nfoo bar\n"), vec!["foo"]);
        assert_eq!(run(&[], "!foo", "foo\nbar\n"), vec!["bar"]);
    }
}
