//! Port of fzf v0.76.0 `src/pattern.go`: pattern parsing and extended search.
//! The `nth` / `with-nth` / delimiter tokenization is not ported (see PARITY.md);
//! items are matched as a single token.

use crate::algo::{self, go_to_lower, normalize_runes, Config, MatchResult};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseMode {
    Smart,
    Ignore,
    Respect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlgoKind {
    V1,
    V2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermType {
    Fuzzy,
    Exact,
    ExactBoundary,
    Prefix,
    Suffix,
    Equal,
}

#[derive(Clone, Debug)]
pub struct Term {
    pub typ: TermType,
    pub inv: bool,
    pub text: Vec<char>,
    pub alt: Option<Vec<char>>,
    pub case_sensitive: bool,
    pub normalize: bool,
}

#[derive(Clone, Debug)]
pub struct Pattern {
    pub fuzzy: bool,
    pub algo: AlgoKind,
    pub extended: bool,
    pub case_sensitive: bool,
    pub normalize: bool,
    pub forward: bool,
    pub with_pos: bool,
    pub text: Vec<char>,
    pub alt: Option<Vec<char>>,
    pub term_sets: Vec<Vec<Term>>,
    /// False when the result must not be sorted (empty query or only inverse terms).
    pub sortable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchOutcome {
    pub score: i32,
    pub offsets: Vec<(i32, i32)>,
}

fn to_nfc(s: &str) -> (String, bool) {
    let nfc: String = s.nfc().collect();
    if nfc == s || s.nfd().collect::<String>() == s {
        (nfc, true)
    } else {
        (s.to_string(), false)
    }
}

fn nfd_alt(s: &str) -> Option<Vec<char>> {
    let nfd: String = s.nfd().collect();
    if nfd != s {
        Some(nfd.chars().collect())
    } else {
        None
    }
}

fn split_tokens(s: &str) -> Vec<&str> {
    if s.is_empty() {
        return vec![""];
    }
    s.split(' ').filter(|t| !t.is_empty()).collect()
}

/// parseTerms: turn a query into OR-sets of ANDed terms.
pub fn parse_terms(
    fuzzy: bool,
    case_mode: CaseMode,
    normalize: bool,
    str_in: &str,
) -> Vec<Vec<Term>> {
    let mut normalize_alt = false;
    let owned: String;
    let s: &str = if normalize {
        let (nfc, alt) = to_nfc(str_in);
        normalize_alt = alt;
        owned = nfc;
        &owned
    } else {
        str_in
    };
    let replaced = s.replace("\\ ", "\t");
    let tokens = split_tokens(&replaced);
    let mut sets: Vec<Vec<Term>> = Vec::new();
    let mut set: Vec<Term> = Vec::new();
    let mut switch_set = false;
    let mut after_bar = false;

    for token in tokens {
        let mut typ = TermType::Fuzzy;
        let mut inv = false;
        let mut text: String = token.replace('\t', " ");
        let lower_text = go_to_lower(&text);
        let case_sensitive =
            case_mode == CaseMode::Respect || (case_mode == CaseMode::Smart && text != lower_text);
        let lower_runes: Vec<char> = lower_text.chars().collect();
        let normalize_term = normalize && lower_runes == normalize_runes(&lower_runes);
        if !case_sensitive {
            text = lower_text;
        }
        if !fuzzy {
            typ = TermType::Exact;
        }

        if !set.is_empty() && !after_bar && text == "|" {
            switch_set = false;
            after_bar = true;
            continue;
        }
        after_bar = false;

        if let Some(rest) = text.strip_prefix('!') {
            inv = true;
            typ = TermType::Exact;
            text = rest.to_string();
        }

        if text != "$" && text.ends_with('$') && !text.is_empty() {
            typ = TermType::Suffix;
            let new_len = text.len() - 1;
            text.truncate(new_len);
        }

        if text.len() > 2 && text.starts_with('\'') && text.ends_with('\'') {
            typ = TermType::ExactBoundary;
            text = text[1..text.len() - 1].to_string();
        } else if let Some(rest) = text.strip_prefix('\'') {
            typ = if fuzzy && !inv {
                TermType::Exact
            } else {
                TermType::Fuzzy
            };
            text = rest.to_string();
        } else if let Some(rest) = text.strip_prefix('^') {
            typ = if typ == TermType::Suffix {
                TermType::Equal
            } else {
                TermType::Prefix
            };
            text = rest.to_string();
        }

        if !text.is_empty() {
            if switch_set {
                sets.push(std::mem::take(&mut set));
            }
            let mut text_runes: Vec<char> = text.chars().collect();
            let term_alt = if normalize_alt { nfd_alt(&text) } else { None };
            if normalize_term {
                text_runes = normalize_runes(&text_runes);
            }
            set.push(Term {
                typ,
                inv,
                text: text_runes,
                alt: term_alt,
                case_sensitive,
                normalize: normalize_term,
            });
            switch_set = true;
        }
    }
    if !set.is_empty() {
        sets.push(set);
    }
    sets
}

/// BuildPattern (subset without nth/delimiter/cache).
#[allow(clippy::too_many_arguments)]
pub fn build_pattern(
    fuzzy: bool,
    algo: AlgoKind,
    extended: bool,
    case_mode: CaseMode,
    normalize: bool,
    forward: bool,
    with_pos: bool,
    runes_in: &[char],
) -> Pattern {
    let raw: String = runes_in.iter().collect();
    let mut as_string: String;
    let mut alt: Option<Vec<char>> = None;
    let mut case_sensitive = true;
    let mut normalize_flag = normalize;
    let mut term_sets: Vec<Vec<Term>> = Vec::new();
    // Upstream: not sortable if there are only inverse search terms.
    let mut sortable = !extended;

    if extended {
        // Trim leading spaces; trim trailing spaces unless escaped with a backslash.
        let mut trimmed: &str = raw.trim_start_matches(' ');
        while trimmed.ends_with(' ') && !trimmed.ends_with("\\ ") {
            trimmed = &trimmed[..trimmed.len() - 1];
        }
        as_string = trimmed.to_string();
        term_sets = parse_terms(fuzzy, case_mode, normalize, &as_string);
        for term_set in &term_sets {
            if term_set.iter().any(|t| !t.inv) {
                sortable = true;
            }
        }
    } else {
        as_string = raw;
        let mut normalize_alt = false;
        if normalize {
            let (nfc, a) = to_nfc(&as_string);
            as_string = nfc;
            normalize_alt = a;
        }
        let lower_string = go_to_lower(&as_string);
        let lower_runes: Vec<char> = lower_string.chars().collect();
        normalize_flag = normalize && lower_runes == normalize_runes(&lower_runes);
        case_sensitive = case_mode == CaseMode::Respect
            || (case_mode == CaseMode::Smart && lower_string != as_string);
        if !case_sensitive {
            as_string = lower_string;
        }
        if normalize_alt {
            alt = nfd_alt(&as_string);
        }
    }

    Pattern {
        fuzzy,
        algo,
        extended,
        case_sensitive,
        normalize: normalize_flag,
        forward,
        with_pos,
        text: as_string.chars().collect(),
        alt,
        term_sets,
        sortable,
    }
}

impl Pattern {
    /// IsEmpty: true when the pattern is effectively empty (matches everything,
    /// no sorting; upstream matcher uses a pass-through merger).
    pub fn is_empty(&self) -> bool {
        if !self.extended {
            self.text.is_empty()
        } else {
            self.term_sets.is_empty()
        }
    }

    fn run_algo(
        &self,
        cfg: &Config,
        typ: TermType,
        case_sensitive: bool,
        normalize: bool,
        text: &[char],
        pattern: &[char],
    ) -> MatchResult {
        match typ {
            TermType::Fuzzy => match self.algo {
                AlgoKind::V1 => algo::fuzzy_match_v1(
                    cfg,
                    case_sensitive,
                    normalize,
                    self.forward,
                    text,
                    pattern,
                ),
                AlgoKind::V2 => algo::fuzzy_match_v2(
                    cfg,
                    case_sensitive,
                    normalize,
                    self.forward,
                    self.with_pos,
                    text,
                    pattern,
                ),
            },
            TermType::Exact => algo::exact_match_naive(
                cfg,
                case_sensitive,
                normalize,
                self.forward,
                false,
                text,
                pattern,
            ),
            TermType::ExactBoundary => algo::exact_match_naive(
                cfg,
                case_sensitive,
                normalize,
                self.forward,
                true,
                text,
                pattern,
            ),
            TermType::Prefix => algo::prefix_match(cfg, case_sensitive, normalize, text, pattern),
            TermType::Suffix => algo::suffix_match(cfg, case_sensitive, normalize, text, pattern),
            TermType::Equal => algo::equal_match(cfg, case_sensitive, normalize, text, pattern),
        }
    }

    fn run_term(&self, cfg: &Config, term: &Term, item: &[char]) -> MatchResult {
        let mut res = self.run_algo(
            cfg,
            term.typ,
            term.case_sensitive,
            term.normalize,
            item,
            &term.text,
        );
        if !res.matched() {
            if let Some(alt) = &term.alt {
                res = self.run_algo(
                    cfg,
                    term.typ,
                    term.case_sensitive,
                    term.normalize,
                    item,
                    alt,
                );
            }
        }
        res
    }

    /// MatchItem for a single-token item (no nth/delimiter).
    pub fn match_item(&self, cfg: &Config, item: &[char]) -> Option<MatchOutcome> {
        if self.extended {
            let mut offsets: Vec<(i32, i32)> = Vec::new();
            let mut total_score = 0i32;
            for term_set in &self.term_sets {
                let mut offset: Option<(i32, i32)> = None;
                let mut current_score = 0i32;
                let mut matched = false;
                for term in term_set {
                    let res = self.run_term(cfg, term, item);
                    if res.matched() {
                        if term.inv {
                            continue;
                        }
                        offset = Some((res.start, res.end));
                        current_score = res.score;
                        matched = true;
                        break;
                    } else if term.inv {
                        offset = Some((0, 0));
                        current_score = 0;
                        matched = true;
                        continue;
                    }
                }
                if matched {
                    offsets.push(offset.unwrap_or((0, 0)));
                    total_score += current_score;
                }
            }
            if offsets.len() == self.term_sets.len() {
                Some(MatchOutcome {
                    score: total_score,
                    offsets,
                })
            } else {
                None
            }
        } else {
            let mut res = self.run_algo(
                cfg,
                if self.fuzzy {
                    TermType::Fuzzy
                } else {
                    TermType::Exact
                },
                self.case_sensitive,
                self.normalize,
                item,
                &self.text,
            );
            if !res.matched() {
                if let Some(alt) = &self.alt {
                    res = self.run_algo(
                        cfg,
                        if self.fuzzy {
                            TermType::Fuzzy
                        } else {
                            TermType::Exact
                        },
                        self.case_sensitive,
                        self.normalize,
                        item,
                        alt,
                    );
                }
            }
            if res.matched() {
                Some(MatchOutcome {
                    score: res.score,
                    offsets: vec![(res.start, res.end)],
                })
            } else {
                None
            }
        }
    }
}
