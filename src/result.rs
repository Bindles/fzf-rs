//! Port of fzf v0.76.0 `src/result.go` sort criteria and ranking.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Criterion {
    Score,
    Chunk,
    Length,
    Begin,
    End,
    Pathname,
}

fn as_u16(val: i64) -> u16 {
    if val > u16::MAX as i64 {
        u16::MAX
    } else if val < 0 {
        0
    } else {
        val as u16
    }
}

/// parseScheme from options.go.
pub fn parse_scheme(s: &str) -> Result<(String, Vec<Criterion>), String> {
    let lower = s.to_lowercase();
    let criteria = match lower.as_str() {
        "history" => vec![Criterion::Score],
        "path" => vec![Criterion::Score, Criterion::Pathname, Criterion::Length],
        "default" => vec![Criterion::Score, Criterion::Length],
        _ => {
            return Err(format!(
                "invalid scoring scheme: {} (expected: default|path|history)",
                lower
            ))
        }
    };
    Ok((lower, criteria))
}

/// parseTiebreak from options.go.
pub fn parse_tiebreak(s: &str) -> Result<Vec<Criterion>, String> {
    let lower = s.to_lowercase();
    let mut criteria = vec![Criterion::Score];
    let mut has_index = false;
    let mut has_chunk = false;
    let mut has_length = false;
    let mut has_begin = false;
    let mut has_end = false;
    let mut has_pathname = false;
    let mut last_piece = String::new();
    for piece in lower.split(',') {
        last_piece = piece.to_string();
        macro_rules! check {
            ($flag:expr, $name:expr) => {{
                if $flag {
                    return Err(format!("duplicate sort criteria: {}", $name));
                }
                if has_index {
                    return Err("index should be the last criterion".to_string());
                }
                $flag = true;
            }};
        }
        match piece {
            "index" => check!(has_index, "index"),
            "chunk" => {
                check!(has_chunk, "chunk");
                criteria.push(Criterion::Chunk);
            }
            "pathname" => {
                check!(has_pathname, "pathname");
                criteria.push(Criterion::Pathname);
            }
            "length" => {
                check!(has_length, "length");
                criteria.push(Criterion::Length);
            }
            "begin" => {
                check!(has_begin, "begin");
                criteria.push(Criterion::Begin);
            }
            "end" => {
                check!(has_end, "end");
                criteria.push(Criterion::End);
            }
            _ => return Err(format!("invalid sort criterion: {}", piece)),
        }
    }
    if criteria.len() > 4 {
        return Err(format!("at most 3 tiebreaks are allowed: {}", last_piece));
    }
    Ok(criteria)
}

/// TrimLength: length in runes after trimming leading and trailing whitespace.
pub fn trim_length(item: &[char]) -> u16 {
    let mut start = 0usize;
    let mut end = item.len();
    while start < end && item[start].is_whitespace() {
        start += 1;
    }
    while end > start && item[end - 1].is_whitespace() {
        end -= 1;
    }
    as_u16((end - start) as i64)
}

/// buildResult: compute the 4 ranking points (primary criterion in points[3]).
pub fn compute_points(
    criteria: &[Criterion],
    item: &[char],
    score: i32,
    offsets: &[(i32, i32)],
) -> [u16; 4] {
    let mut points = [0u16; 4];
    let num_chars = item.len();
    let mut min_begin = u16::MAX as i64;
    let mut min_end = u16::MAX as i64;
    let mut max_end: i64 = 0;
    let mut valid = false;
    for &(b, e) in offsets {
        let b = b as i64;
        let e = e as i64;
        if b < e {
            min_begin = min_begin.min(b);
            min_end = min_end.min(e);
            max_end = max_end.max(e);
            valid = true;
        }
    }
    for (idx, &crit) in criteria.iter().enumerate() {
        let mut val: u16 = u16::MAX;
        match crit {
            Criterion::Score => {
                val = (u16::MAX as i64 - as_u16(score as i64) as i64) as u16;
            }
            Criterion::Chunk => {
                if valid {
                    let mut b = min_begin;
                    let mut e = max_end;
                    while b >= 1 {
                        if item[(b - 1) as usize].is_whitespace() {
                            break;
                        }
                        b -= 1;
                    }
                    while e < num_chars as i64 {
                        if item[e as usize].is_whitespace() {
                            break;
                        }
                        e += 1;
                    }
                    val = as_u16(e - b);
                }
            }
            Criterion::Length => {
                val = trim_length(item);
            }
            Criterion::Pathname => {
                if valid {
                    let mut last_delim: i64 = -1;
                    let mut i = num_chars as i64 - 1;
                    while i >= 0 {
                        let r = item[i as usize];
                        if r == '/' || r == '\\' {
                            last_delim = i;
                            break;
                        }
                        i -= 1;
                    }
                    if last_delim <= min_begin {
                        val = as_u16(min_begin - last_delim);
                    }
                }
            }
            Criterion::Begin | Criterion::End => {
                if valid {
                    let mut white_prefix_len: i64 = 0;
                    for (idx, &r) in item.iter().enumerate() {
                        white_prefix_len = idx as i64;
                        if idx as i64 == min_begin || !r.is_whitespace() {
                            break;
                        }
                    }
                    if crit == Criterion::Begin {
                        val = as_u16(min_end - white_prefix_len);
                    } else {
                        let trimmed = trim_length(item) as i64;
                        val = as_u16(
                            u16::MAX as i64
                                - (u16::MAX as i64 * (max_end - white_prefix_len)) / (trimmed + 1),
                        );
                    }
                }
            }
        }
        points[3 - idx] = val;
    }
    points
}

/// compareRanks: lower points first, then earlier item index (reversed for tac).
pub fn compare_ranks(
    a_points: [u16; 4],
    a_index: usize,
    b_points: [u16; 4],
    b_index: usize,
    tac: bool,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    for idx in (0..4).rev() {
        match a_points[idx].cmp(&b_points[idx]) {
            Ordering::Equal => continue,
            ord => return ord,
        }
    }
    // Go: (irank.item.Index() <= jrank.item.Index()) != tac
    let earlier = a_index <= b_index;
    let less = earlier != tac;
    if less {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_parsing() {
        assert_eq!(
            parse_scheme("default").unwrap().1,
            vec![Criterion::Score, Criterion::Length]
        );
        assert_eq!(
            parse_scheme("PATH").unwrap().1,
            vec![Criterion::Score, Criterion::Pathname, Criterion::Length]
        );
        assert_eq!(parse_scheme("history").unwrap().1, vec![Criterion::Score]);
        assert_eq!(
            parse_scheme("bad").unwrap_err(),
            "invalid scoring scheme: bad (expected: default|path|history)"
        );
    }

    #[test]
    fn tiebreak_parsing() {
        assert_eq!(parse_tiebreak("index").unwrap(), vec![Criterion::Score]);
        assert_eq!(
            parse_tiebreak("length,chunk").unwrap(),
            vec![Criterion::Score, Criterion::Length, Criterion::Chunk]
        );
        assert_eq!(
            parse_tiebreak("index,length").unwrap_err(),
            "index should be the last criterion"
        );
        assert_eq!(
            parse_tiebreak("length,length").unwrap_err(),
            "duplicate sort criteria: length"
        );
        assert_eq!(
            parse_tiebreak("bogus").unwrap_err(),
            "invalid sort criterion: bogus"
        );
    }
}
