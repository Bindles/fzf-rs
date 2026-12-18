//! Port of the fzf v0.76.0 matching algorithms (`src/algo/algo.go` and
//! `src/algo/normalize.go`, MIT License, (c) Junegunn Choi).
//!
//! Scores use `i32` instead of Go's `int16`; on realistic inputs the values
//! are identical (see PARITY.md).

use crate::normalize_table::NORMALIZED;

pub const SCORE_MATCH: i32 = 16;
pub const SCORE_GAP_START: i32 = -3;
pub const SCORE_GAP_EXTENSION: i32 = -1;
pub const BONUS_BOUNDARY: i32 = SCORE_MATCH / 2; // 8
pub const BONUS_NON_WORD: i32 = SCORE_MATCH / 2; // 8
pub const BONUS_CAMEL_123: i32 = BONUS_BOUNDARY + SCORE_GAP_EXTENSION; // 7
pub const BONUS_CONSECUTIVE: i32 = -(SCORE_GAP_START + SCORE_GAP_EXTENSION); // 4
pub const BONUS_FIRST_CHAR_MULTIPLIER: i32 = 2;

/// Size of the Go int16 slab used by the matcher (`slab16Size` in constants.go).
pub const SLAB16_SIZE: i64 = 100 * 1024;

pub type CharClass = usize;
pub const CHAR_WHITE: CharClass = 0;
pub const CHAR_NON_WORD: CharClass = 1;
pub const CHAR_DELIMITER: CharClass = 2;
pub const CHAR_LOWER: CharClass = 3;
pub const CHAR_UPPER: CharClass = 4;
pub const CHAR_LETTER: CharClass = 5;
pub const CHAR_NUMBER: CharClass = 6;
pub const NUM_CLASSES: usize = 7;

/// Scheme-dependent constants computed by `algo.Init`.
#[derive(Clone)]
pub struct Config {
    pub bonus_boundary_white: i32,
    pub bonus_boundary_delimiter: i32,
    pub initial_char_class: CharClass,
    pub ascii_char_classes: [CharClass; 128],
    pub bonus_matrix: [[i32; NUM_CLASSES]; NUM_CLASSES],
    delimiter_chars: &'static str,
}

impl Config {
    pub fn for_scheme(scheme: &str) -> Option<Config> {
        let mut bonus_boundary_white = BONUS_BOUNDARY + 2;
        let mut bonus_boundary_delimiter = BONUS_BOUNDARY + 1;
        let mut initial_char_class = CHAR_WHITE;
        let mut delimiter_chars = "/,:;|";
        match scheme {
            "default" => {}
            "path" => {
                bonus_boundary_white = BONUS_BOUNDARY;
                bonus_boundary_delimiter = BONUS_BOUNDARY + 1;
                if cfg!(windows) {
                    delimiter_chars = "\\/";
                } else {
                    delimiter_chars = "/";
                }
                initial_char_class = CHAR_DELIMITER;
            }
            "history" => {
                bonus_boundary_white = BONUS_BOUNDARY;
                bonus_boundary_delimiter = BONUS_BOUNDARY;
            }
            _ => return None,
        }
        let white_chars = " \t\n\u{0b}\u{0c}\r\u{85}\u{a0}";
        let mut ascii_char_classes = [CHAR_NON_WORD; 128];
        for (i, slot) in ascii_char_classes.iter_mut().enumerate() {
            let ch = i as u8 as char;
            *slot = if ch.is_ascii_lowercase() {
                CHAR_LOWER
            } else if ch.is_ascii_uppercase() {
                CHAR_UPPER
            } else if ch.is_ascii_digit() {
                CHAR_NUMBER
            } else if white_chars.contains(ch) {
                CHAR_WHITE
            } else if delimiter_chars.contains(ch) {
                CHAR_DELIMITER
            } else {
                CHAR_NON_WORD
            };
        }
        let mut cfg = Config {
            bonus_boundary_white,
            bonus_boundary_delimiter,
            initial_char_class,
            ascii_char_classes,
            bonus_matrix: [[0; NUM_CLASSES]; NUM_CLASSES],
            delimiter_chars,
        };
        for i in 0..NUM_CLASSES {
            for j in 0..NUM_CLASSES {
                cfg.bonus_matrix[i][j] = bonus_for(&cfg, i, j);
            }
        }
        Some(cfg)
    }

    pub fn char_class_of(&self, ch: char) -> CharClass {
        if (ch as u32) <= 0x7f {
            self.ascii_char_classes[ch as usize]
        } else {
            char_class_of_non_ascii(self, ch)
        }
    }
}

fn char_class_of_non_ascii(cfg: &Config, ch: char) -> CharClass {
    if ch.is_lowercase() {
        CHAR_LOWER
    } else if ch.is_uppercase() {
        CHAR_UPPER
    } else if ch.is_numeric() {
        CHAR_NUMBER
    } else if ch.is_alphabetic() {
        CHAR_LETTER
    } else if ch.is_whitespace() {
        CHAR_WHITE
    } else if cfg.delimiter_chars.contains(ch) {
        CHAR_DELIMITER
    } else {
        CHAR_NON_WORD
    }
}

fn bonus_for(cfg: &Config, prev_class: CharClass, class: CharClass) -> i32 {
    if class >= CHAR_NON_WORD {
        match prev_class {
            CHAR_WHITE => return cfg.bonus_boundary_white,
            CHAR_DELIMITER => return cfg.bonus_boundary_delimiter,
            CHAR_NON_WORD => return BONUS_BOUNDARY,
            _ => {}
        }
    }
    if (prev_class == CHAR_LOWER && class == CHAR_UPPER)
        || (prev_class != CHAR_NUMBER && class == CHAR_NUMBER)
    {
        return BONUS_CAMEL_123;
    }
    match class {
        CHAR_NON_WORD | CHAR_DELIMITER => BONUS_NON_WORD,
        CHAR_WHITE => cfg.bonus_boundary_white,
        _ => 0,
    }
}

/// Go's simple `unicode.ToLower` (one rune to one rune).
pub fn to_lower_simple(ch: char) -> char {
    if ch.is_ascii_uppercase() {
        ((ch as u8) + 32) as char
    } else if ch.is_ascii() {
        ch
    } else {
        ch.to_lowercase().next().unwrap_or(ch)
    }
}

/// Simple lowercase mapping of a whole string (Go `strings.ToLower`).
pub fn go_to_lower(s: &str) -> String {
    s.chars().map(to_lower_simple).collect()
}

/// `algo.normalizeRune`: fold Latin script letters to ASCII.
pub fn normalize_rune(r: char) -> char {
    let code = r as u32;
    if !(0x00C0..=0xFF61).contains(&code) {
        return r;
    }
    match NORMALIZED.binary_search_by_key(&code, |&(k, _)| k) {
        Ok(idx) => char::from_u32(NORMALIZED[idx].1).unwrap_or(r),
        Err(_) => r,
    }
}

/// `algo.NormalizeRunes`.
pub fn normalize_runes(runes: &[char]) -> Vec<char> {
    runes
        .iter()
        .map(|&r| {
            if !(0x00C0..=0xFF61).contains(&(r as u32)) {
                r
            } else {
                normalize_rune(r)
            }
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchResult {
    pub start: i32,
    pub end: i32,
    pub score: i32,
}

impl MatchResult {
    pub fn none() -> Self {
        MatchResult {
            start: -1,
            end: -1,
            score: 0,
        }
    }
    pub fn empty() -> Self {
        MatchResult {
            start: 0,
            end: 0,
            score: 0,
        }
    }
    pub fn matched(&self) -> bool {
        self.start >= 0
    }
}

fn index_at(index: usize, max: usize, forward: bool) -> usize {
    if forward {
        index
    } else {
        max - index - 1
    }
}

fn lower_if(ch: char, case_sensitive: bool) -> char {
    if case_sensitive {
        return ch;
    }
    if ch.is_ascii_uppercase() {
        ((ch as u8) + 32) as char
    } else if ch.is_ascii() {
        ch
    } else {
        to_lower_simple(ch)
    }
}

fn char_class_of(cfg: &Config, ch: char) -> CharClass {
    cfg.char_class_of(ch)
}

fn bonus_at(cfg: &Config, input: &[char], idx: usize) -> i32 {
    if idx == 0 {
        cfg.bonus_boundary_white
    } else {
        cfg.bonus_matrix[char_class_of(cfg, input[idx - 1])][char_class_of(cfg, input[idx])]
    }
}

/// FuzzyMatchV2: Smith-Waterman style DP (optimal alignment).
pub fn fuzzy_match_v2(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    forward: bool,
    with_pos: bool,
    input: &[char],
    pattern: &[char],
) -> MatchResult {
    let m = pattern.len();
    if m == 0 {
        return MatchResult::empty();
    }
    let n = input.len();
    if m > n {
        return MatchResult::none();
    }
    // Upstream falls back to the greedy V1 on the int16 slab limit or long patterns.
    if (n as i64) * (m as i64) > SLAB16_SIZE || m > 1000 {
        return fuzzy_match_v1(cfg, case_sensitive, normalize, forward, input, pattern);
    }

    // Phase 2. Bonus for each position, first occurrences and row 0.
    let mut t: Vec<char> = Vec::with_capacity(n);
    let mut b_arr: Vec<i32> = vec![0; n];
    let mut h0: Vec<i32> = vec![0; n];
    let mut c0: Vec<i32> = vec![0; n];
    let mut f_arr: Vec<i32> = vec![0; m];
    let mut max_score: i32 = 0;
    let mut max_score_pos: usize = 0;
    let mut pidx: usize = 0;
    let mut last_idx: usize = 0;
    let pchar0 = pattern[0];
    let mut pchar = pchar0;
    let mut prev_h0: i32 = 0;
    let mut prev_class = cfg.initial_char_class;
    let mut in_gap = false;
    for (off, &orig) in input.iter().enumerate() {
        let mut ch = orig;
        let class;
        if (ch as u32) <= 0x7f {
            class = cfg.ascii_char_classes[ch as usize];
            if !case_sensitive && class == CHAR_UPPER {
                ch = ((ch as u8) + 32) as char;
            }
        } else {
            class = char_class_of_non_ascii(cfg, ch);
            if !case_sensitive && class == CHAR_UPPER {
                ch = to_lower_simple(ch);
            }
            if normalize {
                ch = normalize_rune(ch);
            }
        }
        t.push(ch);
        let bonus = cfg.bonus_matrix[prev_class][class];
        b_arr[off] = bonus;
        prev_class = class;

        if ch == pchar {
            if pidx < m {
                f_arr[pidx] = off as i32;
                pidx += 1;
                pchar = pattern[if pidx < m { pidx } else { m - 1 }];
            }
            last_idx = off;
        }

        if ch == pchar0 {
            let score = SCORE_MATCH + bonus * BONUS_FIRST_CHAR_MULTIPLIER;
            h0[off] = score;
            c0[off] = 1;
            if m == 1 && ((forward && score > max_score) || (!forward && score >= max_score)) {
                max_score = score;
                max_score_pos = off;
                if forward && bonus >= BONUS_BOUNDARY {
                    break;
                }
            }
            in_gap = false;
        } else {
            if in_gap {
                h0[off] = (prev_h0 + SCORE_GAP_EXTENSION).max(0);
            } else {
                h0[off] = (prev_h0 + SCORE_GAP_START).max(0);
            }
            c0[off] = 0;
            in_gap = true;
        }
        prev_h0 = h0[off];
    }
    if pidx != m {
        return MatchResult::none();
    }
    if m == 1 {
        return MatchResult {
            start: max_score_pos as i32,
            end: max_score_pos as i32 + 1,
            score: max_score,
        };
    }

    // Phase 3. Score matrix.
    let f0 = f_arr[0] as usize;
    let width = last_idx - f0 + 1;
    let mut h = vec![0i32; width * m];
    let mut c = vec![0i32; width * m];
    h[..=last_idx - f0].copy_from_slice(&h0[f0..=last_idx]);
    c[..=last_idx - f0].copy_from_slice(&c0[f0..=last_idx]);
    for off in 0..m - 1 {
        let f = f_arr[off + 1] as usize;
        let pchar = pattern[off + 1];
        let pidx = off + 1;
        let row = pidx * width;
        let mut in_gap = false;
        for col in f..=last_idx {
            let j0 = col - f0;
            let left = row + j0 - 1;
            let s2 = if in_gap {
                h[left] + SCORE_GAP_EXTENSION
            } else {
                h[left] + SCORE_GAP_START
            };
            let mut s1 = 0i32;
            let mut consecutive = 0i32;
            if pchar == t[col] {
                let diag = row - width + j0 - 1;
                s1 = h[diag] + SCORE_MATCH;
                let mut b = b_arr[col];
                consecutive = c[diag] + 1;
                if consecutive > 1 {
                    let fb = b_arr[col + 1 - consecutive as usize];
                    if b >= BONUS_BOUNDARY && b > fb {
                        consecutive = 1;
                    } else {
                        b = b.max(BONUS_CONSECUTIVE).max(fb);
                    }
                }
                if s1 + b < s2 {
                    s1 += b_arr[col];
                    consecutive = 0;
                } else {
                    s1 += b;
                }
            }
            c[row + j0] = consecutive;
            in_gap = s1 < s2;
            let score = s1.max(s2).max(0);
            if pidx == m - 1 && ((forward && score > max_score) || (!forward && score >= max_score))
            {
                max_score = score;
                max_score_pos = col;
            }
            h[row + j0] = score;
        }
    }

    // Phase 4. Backtrace for the accurate start position (used by --tiebreak=chunk/pathname).
    let mut j = f0;
    if with_pos {
        let mut i = m - 1;
        j = max_score_pos;
        let mut prefer_match = true;
        loop {
            let big_i = i * width;
            let j0 = j - f0;
            let s = h[big_i + j0];
            let mut s1 = 0i32;
            let mut s2 = 0i32;
            if i > 0 && j >= f_arr[i] as usize {
                s1 = h[big_i - width + j0 - 1];
            }
            if j > f_arr[i] as usize {
                s2 = h[big_i + j0 - 1];
            }
            let row = i;
            if s > s1 && (s > s2 || (s == s2 && prefer_match)) {
                if i == 0 {
                    break;
                }
                i -= 1;
            }
            prefer_match = c[big_i + j0] > 1
                || (row + 1 < m
                    && j < last_idx
                    && (j + 1) as i32 >= f_arr[row + 1]
                    && c[big_i + width + j0 + 1] > 0);
            if j == 0 {
                break;
            }
            j -= 1;
        }
    }
    MatchResult {
        start: j as i32,
        end: max_score_pos as i32 + 1,
        score: max_score,
    }
}

/// calculateScore: score of an exact substring [sidx, eidx).
pub fn calculate_score(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    text: &[char],
    pattern: &[char],
    sidx: usize,
    eidx: usize,
) -> i32 {
    let mut pidx = 0usize;
    let mut score = 0i32;
    let mut in_gap = false;
    let mut consecutive = 0i32;
    let mut first_bonus = 0i32;
    let mut prev_class = if sidx > 0 {
        char_class_of(cfg, text[sidx - 1])
    } else {
        cfg.initial_char_class
    };
    for &orig in text.iter().take(eidx).skip(sidx) {
        let class = char_class_of(cfg, orig);
        let mut ch = lower_if(orig, case_sensitive);
        if normalize {
            ch = normalize_rune(ch);
        }
        if pidx < pattern.len() && ch == pattern[pidx] {
            score += SCORE_MATCH;
            let mut bonus = cfg.bonus_matrix[prev_class][class];
            if consecutive == 0 {
                first_bonus = bonus;
            } else {
                if bonus >= BONUS_BOUNDARY && bonus > first_bonus {
                    first_bonus = bonus;
                }
                bonus = bonus.max(first_bonus).max(BONUS_CONSECUTIVE);
            }
            if pidx == 0 {
                score += bonus * BONUS_FIRST_CHAR_MULTIPLIER;
            } else {
                score += bonus;
            }
            in_gap = false;
            consecutive += 1;
            pidx += 1;
        } else {
            if in_gap {
                score += SCORE_GAP_EXTENSION;
            } else {
                score += SCORE_GAP_START;
            }
            in_gap = true;
            consecutive = 0;
            first_bonus = 0;
        }
        prev_class = class;
    }
    score
}

/// FuzzyMatchV1: greedy forward scan plus backward trim.
pub fn fuzzy_match_v1(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    forward: bool,
    text: &[char],
    pattern: &[char],
) -> MatchResult {
    if pattern.is_empty() {
        return MatchResult::empty();
    }
    let len_runes = text.len();
    let len_pattern = pattern.len();
    let mut pidx = 0usize;
    let mut sidx: i32 = -1;
    let mut eidx: i32 = -1;

    for index in 0..len_runes {
        let idx = index_at(index, len_runes, forward);
        let mut ch = lower_if(text[idx], case_sensitive);
        if normalize {
            ch = normalize_rune(ch);
        }
        let pchar = pattern[index_at(pidx, len_pattern, forward)];
        if ch == pchar {
            if sidx < 0 {
                sidx = index as i32;
            }
            pidx += 1;
            if pidx == len_pattern {
                eidx = index as i32 + 1;
                break;
            }
        }
    }

    if sidx >= 0 && eidx >= 0 {
        pidx -= 1;
        let mut index = eidx as i64 - 1;
        while index >= sidx as i64 {
            let tidx = index_at(index as usize, len_runes, forward);
            let mut ch = lower_if(text[tidx], case_sensitive);
            if normalize {
                ch = normalize_rune(ch);
            }
            let pidx_ = index_at(pidx, len_pattern, forward);
            if ch == pattern[pidx_] {
                if pidx == 0 {
                    sidx = index as i32;
                    break;
                }
                pidx -= 1;
            }
            index -= 1;
        }
        let (s, e) = if !forward {
            (len_runes as i32 - eidx, len_runes as i32 - sidx)
        } else {
            (sidx, eidx)
        };
        let score = calculate_score(
            cfg,
            case_sensitive,
            normalize,
            text,
            pattern,
            s as usize,
            e as usize,
        );
        return MatchResult {
            start: s,
            end: e,
            score,
        };
    }
    MatchResult::none()
}

/// ExactMatchNaive / ExactMatchBoundary.
pub fn exact_match_naive(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    forward: bool,
    boundary_check: bool,
    text: &[char],
    pattern: &[char],
) -> MatchResult {
    if pattern.is_empty() {
        return MatchResult::empty();
    }
    let len_runes = text.len();
    let len_pattern = pattern.len();
    if len_runes < len_pattern {
        return MatchResult::none();
    }
    let mut pidx = 0usize;
    let mut best_pos: i64 = -1;
    let mut bonus = 0i32;
    let mut bbonus = 0i32;
    let mut best_bonus = -1i32;
    let mut index: i64 = 0;
    while index < len_runes as i64 {
        let index_ = index_at(index as usize, len_runes, forward);
        let mut ch = lower_if(text[index_], case_sensitive);
        if normalize {
            ch = normalize_rune(ch);
        }
        let pidx_ = index_at(pidx, len_pattern, forward);
        let pchar = pattern[pidx_];
        let mut ok = pchar == ch;
        if ok {
            if pidx_ == 0 {
                bonus = bonus_at(cfg, text, index_);
            }
            if boundary_check {
                if forward && pidx_ == 0 {
                    bbonus = bonus;
                } else if !forward && pidx_ == len_pattern - 1 {
                    if index_ < len_runes - 1 {
                        bbonus = bonus_at(cfg, text, index_ + 1);
                    } else {
                        bbonus = cfg.bonus_boundary_white;
                    }
                }
                ok = bbonus >= BONUS_BOUNDARY;
                if ok && pidx_ == 0 {
                    ok = index_ == 0 || char_class_of(cfg, text[index_ - 1]) <= CHAR_DELIMITER;
                }
                if ok && pidx_ == len_pattern - 1 {
                    ok = index_ == len_runes - 1
                        || char_class_of(cfg, text[index_ + 1]) <= CHAR_DELIMITER;
                }
            }
        }
        if ok {
            pidx += 1;
            if pidx == len_pattern {
                if bonus > best_bonus {
                    best_pos = index;
                    best_bonus = bonus;
                }
                if bonus >= BONUS_BOUNDARY {
                    break;
                }
                index -= pidx as i64 - 1;
                pidx = 0;
                bonus = 0;
            }
        } else {
            index -= pidx as i64;
            pidx = 0;
            bonus = 0;
        }
        index += 1;
    }
    if best_pos >= 0 {
        let (sidx, eidx): (usize, usize) = if forward {
            (
                (best_pos - len_pattern as i64 + 1) as usize,
                (best_pos + 1) as usize,
            )
        } else {
            (
                len_runes - (best_pos as usize + 1),
                len_runes - (best_pos as usize + 1 - len_pattern),
            )
        };
        let score = if boundary_check {
            let mut score = bonus;
            let mut deduct = (bonus - BONUS_BOUNDARY) + 1;
            if sidx > 0 && text[sidx - 1] == '_' {
                score -= deduct + 1;
                deduct = 1;
            }
            if eidx < len_runes && text[eidx] == '_' {
                score -= deduct;
            }
            score
                + SCORE_MATCH * len_pattern as i32
                + cfg.bonus_boundary_white * (len_pattern as i32 + 1)
        } else {
            calculate_score(cfg, case_sensitive, normalize, text, pattern, sidx, eidx)
        };
        return MatchResult {
            start: sidx as i32,
            end: eidx as i32,
            score,
        };
    }
    MatchResult::none()
}

fn leading_whitespaces(text: &[char]) -> usize {
    text.iter().take_while(|c| c.is_whitespace()).count()
}

fn trailing_whitespaces(text: &[char]) -> usize {
    text.iter().rev().take_while(|c| c.is_whitespace()).count()
}

/// PrefixMatch.
pub fn prefix_match(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    text: &[char],
    pattern: &[char],
) -> MatchResult {
    if pattern.is_empty() {
        return MatchResult::empty();
    }
    let trimmed = if !pattern[0].is_whitespace() {
        leading_whitespaces(text)
    } else {
        0
    };
    if text.len() < trimmed + pattern.len() {
        return MatchResult::none();
    }
    for (index, &r) in pattern.iter().enumerate() {
        let mut ch = text[trimmed + index];
        if !case_sensitive {
            ch = to_lower_simple(ch);
        }
        if normalize {
            ch = normalize_rune(ch);
        }
        if ch != r {
            return MatchResult::none();
        }
    }
    let end = trimmed + pattern.len();
    let score = calculate_score(cfg, case_sensitive, normalize, text, pattern, trimmed, end);
    MatchResult {
        start: trimmed as i32,
        end: end as i32,
        score,
    }
}

/// SuffixMatch.
pub fn suffix_match(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    text: &[char],
    pattern: &[char],
) -> MatchResult {
    let len_runes = text.len();
    let mut trimmed = len_runes;
    if pattern.is_empty() || !pattern[pattern.len() - 1].is_whitespace() {
        trimmed -= trailing_whitespaces(text);
    }
    if pattern.is_empty() {
        return MatchResult {
            start: trimmed as i32,
            end: trimmed as i32,
            score: 0,
        };
    }
    if trimmed < pattern.len() {
        return MatchResult::none();
    }
    let diff = trimmed - pattern.len();
    for (index, &r) in pattern.iter().enumerate() {
        let mut ch = text[index + diff];
        if !case_sensitive {
            ch = to_lower_simple(ch);
        }
        if normalize {
            ch = normalize_rune(ch);
        }
        if ch != r {
            return MatchResult::none();
        }
    }
    let score = calculate_score(cfg, case_sensitive, normalize, text, pattern, diff, trimmed);
    MatchResult {
        start: diff as i32,
        end: trimmed as i32,
        score,
    }
}

/// EqualMatch.
pub fn equal_match(
    cfg: &Config,
    case_sensitive: bool,
    normalize: bool,
    text: &[char],
    pattern: &[char],
) -> MatchResult {
    let len_pattern = pattern.len();
    if len_pattern == 0 {
        return MatchResult::none();
    }
    let trimmed = if !pattern[0].is_whitespace() {
        leading_whitespaces(text)
    } else {
        0
    };
    let trim_end = if !pattern[len_pattern - 1].is_whitespace() {
        trailing_whitespaces(text)
    } else {
        0
    };
    if text.len() != trimmed + trim_end + len_pattern {
        return MatchResult::none();
    }
    let mut matched = true;
    if normalize {
        for (idx, &pchar) in pattern.iter().enumerate() {
            let mut ch = text[trimmed + idx];
            if !case_sensitive {
                ch = to_lower_simple(ch);
            }
            if normalize_rune(pchar) != normalize_rune(ch) {
                matched = false;
                break;
            }
        }
    } else {
        let slice = &text[trimmed..text.len() - trim_end];
        if case_sensitive {
            matched = slice == pattern;
        } else {
            matched = slice
                .iter()
                .map(|&c| to_lower_simple(c))
                .eq(pattern.iter().copied());
        }
    }
    if matched {
        let score = (SCORE_MATCH + cfg.bonus_boundary_white) * len_pattern as i32
            + (BONUS_FIRST_CHAR_MULTIPLIER - 1) * cfg.bonus_boundary_white;
        MatchResult {
            start: trimmed as i32,
            end: (trimmed + len_pattern) as i32,
            score,
        }
    } else {
        MatchResult::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(scheme: &str) -> Config {
        Config::for_scheme(scheme).unwrap()
    }

    #[test]
    fn init_schemes() {
        assert!(Config::for_scheme("default").is_some());
        assert!(Config::for_scheme("path").is_some());
        assert!(Config::for_scheme("history").is_some());
        assert!(Config::for_scheme("bogus").is_none());
        assert_eq!(m("default").bonus_boundary_white, 10);
        assert_eq!(m("default").bonus_boundary_delimiter, 9);
        assert_eq!(m("path").bonus_boundary_white, 8);
        assert_eq!(m("history").bonus_boundary_delimiter, 8);
        assert_eq!(m("path").initial_char_class, CHAR_DELIMITER);
        assert_eq!(m("default").initial_char_class, CHAR_WHITE);
    }

    #[test]
    fn normalize_folds_latin() {
        assert_eq!(normalize_rune('é'), 'e');
        assert_eq!(normalize_rune('É'), 'E');
        assert_eq!(normalize_rune('ß'), 's'); // upstream folds sharp s to 's'
        assert_eq!(normalize_rune('a'), 'a');
        assert_eq!(normalize_rune('Ａ'), 'A');
    }

    #[test]
    fn exact_basic() {
        let cfg = m("default");
        let text: Vec<char> = "foobar".chars().collect();
        let pat: Vec<char> = "oob".chars().collect();
        let res = exact_match_naive(&cfg, false, true, true, false, &text, &pat);
        assert_eq!((res.start, res.end), (1, 4));
        let no_match: Vec<char> = "x".chars().collect();
        assert!(exact_match_naive(&cfg, false, true, true, false, &text, &no_match).start < 0);
    }

    #[test]
    fn fuzzy_v1_v2_agree_on_simple() {
        let cfg = m("default");
        let text: Vec<char> = "foobar".chars().collect();
        let pat: Vec<char> = "fb".chars().collect();
        let v2 = fuzzy_match_v2(&cfg, false, true, true, false, &text, &pat);
        let v1 = fuzzy_match_v1(&cfg, false, true, true, &text, &pat);
        assert!(v2.matched() && v1.matched());
        assert_eq!(v2.score, v1.score);
    }
}
