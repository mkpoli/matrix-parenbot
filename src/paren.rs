//! Parenthesis and bracket matching engine.
//!
//! Bracket pairs combine the lists from `scturtle/parenbot`, `shouya/parenbot-ex`,
//! and `Nat-Lab/parenbot-telegram`, with tolerant stack matching inspired by
//! `xiaq/parenbot` and mismatch detection from `Nat-Lab/parenbot-telegram`.

use serde::{Deserialize, Serialize};

/// Core opener/closer pairs (excluding ASCII `<` / `>`).
const BASE_PAIRS: &[(char, char)] = &[
    ('(', ')'),
    ('[', ']'),
    ('{', '}'),
    ('（', '）'),
    ('［', '］'),
    ('｛', '｝'),
    ('⦅', '⦆'),
    ('〚', '〛'),
    ('⦃', '⦄'),
    ('“', '”'),
    ('‘', '’'),
    ('‹', '›'),
    ('«', '»'),
    ('「', '」'),
    ('〈', '〉'),
    ('《', '》'),
    ('【', '】'),
    ('〔', '〕'),
    ('⦗', '⦘'),
    ('『', '』'),
    ('〖', '〗'),
    ('〘', '〙'),
    ('｢', '｣'),
    ('⟦', '⟧'),
    ('⟨', '⟩'),
    ('⟪', '⟫'),
    ('⟮', '⟯'),
    ('⟬', '⟭'),
    ('⌈', '⌉'),
    ('⌊', '⌋'),
    ('⦇', '⦈'),
    ('⦉', '⦊'),
    ('❛', '❜'),
    ('❝', '❞'),
    ('❨', '❩'),
    ('❪', '❫'),
    ('❴', '❵'),
    ('❬', '❭'),
    ('❮', '❯'),
    ('❰', '❱'),
    ('❲', '❳'),
    ('⏜', '⏝'),
    ('⎴', '⎵'),
    ('⏞', '⏟'),
    ('⏠', '⏡'),
    ('﹁', '﹂'),
    ('﹃', '﹄'),
    ('︹', '︺'),
    ('︻', '︼'),
    ('︗', '︘'),
    ('︿', '﹀'),
    ('︽', '︾'),
    ('﹇', '﹈'),
    ('︷', '︸'),
    // Additional pairs from Nat-Lab/parenbot-telegram
    ('〝', '〞'),
    ('︵', '︶'),
    ('〈', '〉'),
    ('⦑', '⦒'),
    ('⧼', '⧽'),
    ('﹙', '﹚'),
    ('﹛', '﹜'),
    ('﹝', '﹞'),
    ('⁽', '⁾'),
    ('₍', '₎'),
    ('⦋', '⦌'),
    ('⦍', '⦎'),
    ('⦏', '⦐'),
    ('⁅', '⁆'),
    ('⸢', '⸣'),
    ('⸤', '⸥'),
    ('⟅', '⟆'),
    ('⦓', '⦔'),
    ('⦕', '⦖'),
    ('⸦', '⸧'),
    ('⸨', '⸩'),
    ('｟', '｠'),
    ('⧘', '⧙'),
    ('⧚', '⧛'),
    ('⸜', '⸝'),
    ('⸌', '⸍'),
    ('⸂', '⸃'),
    ('⸄', '⸅'),
    ('⸉', '⸊'),
    ('᚛', '᚜'),
    ('༺', '༻'),
    ('༼', '༽'),
    // Additional Unicode Ps/Pe & Pi/Pf pairs (including ornate & supplemental brackets)
    ('⸠', '⸡'),
    ('⹕', '⹖'),
    ('⹗', '⹘'),
    ('⹙', '⹚'),
    ('⹛', '⹜'),
    ('﴾', '﴿'),
    // Geometric corners and multi-line math bracket pieces
    ('⌜', '⌝'),
    ('⌞', '⌟'),
    ('⎛', '⎞'),
    ('⎜', '⎟'),
    ('⎝', '⎠'),
    ('⎡', '⎤'),
    ('⎢', '⎥'),
    ('⎣', '⎦'),
    ('⎧', '⎫'),
    ('⎨', '⎬'),
    ('⎩', '⎭'),
    ('⎰', '⎱'),
    ('⟔', '⟓'),
];

/// Options controlling how message text is preprocessed and matched.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MatchOptions {
    /// Include ASCII `<` and `>` as brackets.
    pub include_angle_brackets: bool,
    /// Ignore `http://` and `https://` URLs.
    pub ignore_urls: bool,
    /// Ignore Markdown fenced and inline code spans.
    pub ignore_code: bool,
    /// Ignore common ASCII emoticons such as `:)` and `:(`.
    pub ignore_emoticons: bool,
    /// Also emit matching openers for stray unmatched closing brackets (e.g. `等着︶` -> `︵`).
    pub close_unmatched_closers: bool,
    /// Maximum number of closing characters returned.
    pub max_close_len: usize,
}

impl Default for MatchOptions {
    fn default() -> Self {
        Self {
            include_angle_brackets: false,
            ignore_urls: true,
            ignore_code: true,
            ignore_emoticons: true,
            close_unmatched_closers: true,
            max_close_len: 64,
        }
    }
}

/// Result of inspecting a message for unclosed brackets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchOutcome {
    /// No unclosed openers remain.
    Balanced,
    /// One or more openers remain unclosed with clean nesting.
    Unclosed { closing: String },
    /// One or more openers remain unclosed and mismatched/stray closers were seen.
    Mismatched { closing: String },
}

fn closer_for(ch: char, include_angle: bool) -> Option<char> {
    if include_angle && ch == '<' {
        return Some('>');
    }
    BASE_PAIRS.iter().find(|&&(l, _)| l == ch).map(|&(_, r)| r)
}

fn opener_for(ch: char, include_angle: bool) -> Option<char> {
    if include_angle && ch == '>' {
        return Some('<');
    }
    BASE_PAIRS.iter().find(|&&(_, r)| r == ch).map(|&(l, _)| l)
}

/// Strip Matrix rich-reply fallback lines (`> ...` at the top of a message).
pub fn strip_matrix_reply_fallback(text: &str) -> &str {
    if !text.starts_with("> ") && text != ">" {
        return text;
    }
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("> ") || line == ">\n" || line == ">" {
            offset += line.len();
        } else if line == "\n" || line == "\r\n" {
            offset += line.len();
            break;
        } else {
            break;
        }
    }
    &text[offset..]
}

fn strip_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut i = 0;
    while i < len {
        if chars[i] == '`' {
            let mut ticks = 0;
            while i + ticks < len && chars[i + ticks] == '`' {
                ticks += 1;
            }
            // Look for a matching closing run of the same backtick length.
            let mut j = i + ticks;
            let mut found = None;
            while j + ticks <= len {
                if chars[j..j + ticks].iter().all(|&c| c == '`') {
                    found = Some(j + ticks);
                    break;
                }
                j += 1;
            }
            if let Some(end) = found {
                out.push(' ');
                i = end;
            } else {
                // Unclosed backtick run; keep literal characters.
                for _ in 0..ticks {
                    out.push('`');
                }
                i += ticks;
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn strip_urls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find("http://").or_else(|| rest.find("https://")) {
        // Pick whichever appears earliest.
        let pos = match (rest.find("http://"), rest.find("https://")) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => pos,
        };
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        let end = after.find(char::is_whitespace).unwrap_or(after.len());
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

const EMOTICONS: &[&str] = &[
    ":-(", ":-)", ";-(", ";-)", "=-)", "=-(", ":'(", ":')", ":-D", ":-[", ":-]", "8-)", "B-)",
    ":(", ":)", ";(", ";)", "=(", "=)", "8)", "8(", "B)", "(: ", "):", "(:", "):",
];

fn is_emoticon_boundary(ch: Option<char>) -> bool {
    match ch {
        None => true,
        Some(c) => c.is_whitespace() || matches!(c, ',' | '.' | '!' | '?' | '~'),
    }
}

fn strip_emoticons(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut idx = 0;
    while idx < text.len() {
        let prev = text[..idx].chars().next_back();
        let rest = &text[idx..];
        let mut matched = None;
        if is_emoticon_boundary(prev) {
            for &emo in EMOTICONS {
                let emo = emo.trim();
                if let Some(stripped) = rest.strip_prefix(emo) {
                    let next = stripped.chars().next();
                    if is_emoticon_boundary(next) {
                        matched = Some(emo.len());
                        break;
                    }
                }
            }
        }
        if let Some(mlen) = matched {
            out.push(' ');
            idx += mlen;
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            idx += ch.len_utf8();
        }
    }
    out
}

fn strip_list_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        let prefix_len = line.len() - trimmed.len();
        let bytes = trimmed.as_bytes();
        let mut i = 0;
        while i < bytes.len() && bytes[i].is_ascii_alphanumeric() && i < 4 {
            i += 1;
        }
        if i > 0
            && i < bytes.len()
            && bytes[i] == b')'
            && (i + 1 == bytes.len() || bytes[i + 1].is_ascii_whitespace())
        {
            out.push_str(&line[..prefix_len]);
            out.push_str(&trimmed[i + 1..]);
        } else {
            out.push_str(line);
        }
    }
    out
}

/// Inspect `text` and return any closing/opening brackets needed.
pub fn match_parens(text: &str, opts: &MatchOptions) -> MatchOutcome {
    let mut cleaned = strip_matrix_reply_fallback(text).to_string();
    if opts.ignore_code {
        cleaned = strip_code(&cleaned);
    }
    if opts.ignore_urls {
        cleaned = strip_urls(&cleaned);
    }
    if opts.ignore_emoticons {
        cleaned = strip_emoticons(&cleaned);
    }
    if opts.close_unmatched_closers {
        cleaned = strip_list_markers(&cleaned);
    }

    let chars: Vec<char> = cleaned.chars().collect();
    let mut stack: Vec<char> = Vec::new();
    let mut missing_openers: Vec<char> = Vec::new();
    let mut mismatched = false;

    for (idx, &ch) in chars.iter().enumerate() {
        // Ignore right single quotation mark used as an ASCII/Latin apostrophe (e.g. don’t).
        // Using `is_ascii_alphabetic()` avoids swallowing closing quotes followed by CJK/Hangul
        // particles such as `‘ら’의` or `‘word’의`.
        if ch == '’' {
            let prev_ascii = idx > 0 && chars[idx - 1].is_ascii_alphabetic();
            let next_ascii = idx + 1 < chars.len() && chars[idx + 1].is_ascii_alphabetic();
            if prev_ascii && next_ascii {
                continue;
            }
        }

        if let Some(expected_closer) = closer_for(ch, opts.include_angle_brackets) {
            stack.push(expected_closer);
        } else if let Some(expected_opener) = opener_for(ch, opts.include_angle_brackets) {
            if stack.last().copied() == Some(ch) {
                stack.pop();
            } else {
                mismatched = true;
                // Tolerant pop (from xiaq/parenbot): remove the nearest matching opener if present.
                if let Some(pos) = stack.iter().rposition(|&c| c == ch) {
                    stack.remove(pos);
                } else if opts.close_unmatched_closers {
                    missing_openers.push(expected_opener);
                }
            }
        }
    }

    if stack.is_empty() && missing_openers.is_empty() {
        return MatchOutcome::Balanced;
    }

    let closing: String = missing_openers
        .into_iter()
        .rev()
        .chain(stack.into_iter().rev())
        .take(opts.max_close_len)
        .collect();

    if mismatched {
        MatchOutcome::Mismatched { closing }
    } else {
        MatchOutcome::Unclosed { closing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_simple_unmatched_parens() {
        let opts = MatchOptions::default();
        assert_eq!(
            match_parens("补全我啊(", &opts),
            MatchOutcome::Unclosed {
                closing: ")".into()
            }
        );
        assert_eq!(
            match_parens("hello （世界 【test", &opts),
            MatchOutcome::Unclosed {
                closing: "】）".into()
            }
        );
        assert_eq!(
            match_parens("草﴾", &opts),
            MatchOutcome::Unclosed {
                closing: "﴿".into()
            }
        );
        assert_eq!(
            match_parens("⹕test⹙", &opts),
            MatchOutcome::Unclosed {
                closing: "⹚⹖".into()
            }
        );
    }

    #[test]
    fn balanced_text_returns_balanced() {
        let opts = MatchOptions::default();
        assert_eq!(match_parens("(hello [world])", &opts), MatchOutcome::Balanced);
        assert_eq!(match_parens("no brackets at all", &opts), MatchOutcome::Balanced);
        assert_eq!(match_parens("1) first item\n2) second", &opts), MatchOutcome::Balanced);
    }

    #[test]
    fn closes_stray_closing_brackets() {
        let opts = MatchOptions::default();
        assert_eq!(
            match_parens("等着︶", &opts),
            MatchOutcome::Mismatched {
                closing: "︵".into()
            }
        );
        assert_eq!(
            match_parens("stray closer only)", &opts),
            MatchOutcome::Mismatched {
                closing: "(".into()
            }
        );
        let opts_off = MatchOptions {
            close_unmatched_closers: false,
            ..Default::default()
        };
        assert_eq!(match_parens("等着︶", &opts_off), MatchOutcome::Balanced);
    }

    #[test]
    fn detects_mismatched_nesting() {
        let opts = MatchOptions::default();
        assert_eq!(
            match_parens("([)", &opts),
            MatchOutcome::Mismatched {
                closing: "]".into()
            }
        );
        assert_eq!(
            match_parens(") (", &opts),
            MatchOutcome::Mismatched {
                closing: "()".into()
            }
        );
        assert_eq!(
            match_parens("）（", &opts),
            MatchOutcome::Mismatched {
                closing: "（）".into()
            }
        );
    }

    #[test]
    fn ignores_matrix_reply_fallback() {
        let opts = MatchOptions::default();
        let body = "> <@alice:example.org> 补全我啊(\n\nthanks!";
        assert_eq!(match_parens(body, &opts), MatchOutcome::Balanced);
    }

    #[test]
    fn ignores_urls_code_and_emoticons() {
        let opts = MatchOptions::default();
        assert_eq!(
            match_parens("see https://en.wikipedia.org/wiki/Foo_(bar for details", &opts),
            MatchOutcome::Balanced
        );
        assert_eq!(
            match_parens("call `foo(bar` and ```rust\nfn x(\n```", &opts),
            MatchOutcome::Balanced
        );
        assert_eq!(match_parens("oh no :(", &opts), MatchOutcome::Balanced);
        assert_eq!(match_parens("yay :)", &opts), MatchOutcome::Balanced);
    }

    #[test]
    fn handles_curly_apostrophe_without_false_mismatch() {
        let opts = MatchOptions::default();
        assert_eq!(
            match_parens("(don’t forget", &opts),
            MatchOutcome::Unclosed {
                closing: ")".into()
            }
        );
        assert_eq!(match_parens("‘don’t’", &opts), MatchOutcome::Balanced);
    }

    #[test]
    fn closes_curly_single_quotes_before_cjk_and_hangul_particles() {
        let opts = MatchOptions::default();
        assert_eq!(
            match_parens("‘ら’의點이랑 ‘ぬ’의 첫 畵이 이어져 있어서 재미있네", &opts),
            MatchOutcome::Balanced
        );
        assert_eq!(match_parens("‘word’의", &opts), MatchOutcome::Balanced);
        assert_eq!(match_parens("‘字’的寫法", &opts), MatchOutcome::Balanced);
    }

    #[test]
    fn respects_angle_bracket_option() {
        let mut opts = MatchOptions::default();
        assert_eq!(match_parens("a < b", &opts), MatchOutcome::Balanced);
        opts.include_angle_brackets = true;
        assert_eq!(
            match_parens("a < b", &opts),
            MatchOutcome::Unclosed {
                closing: ">".into()
            }
        );
    }

    #[test]
    fn truncates_to_max_close_len() {
        let opts = MatchOptions {
            max_close_len: 3,
            ..Default::default()
        };
        assert_eq!(
            match_parens("((((((", &opts),
            MatchOutcome::Unclosed {
                closing: ")))".into()
            }
        );
    }
}
