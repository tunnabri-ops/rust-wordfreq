//! Turning raw text into words, bigrams and characters.

/// Split text into words. A word is a run of alphanumeric characters;
/// apostrophes and hyphens inside a word are kept ("don't", "well-known"),
/// leading/trailing ones are trimmed. Unicode letters are supported, so
/// Bengali, Arabic or accented text tokenizes correctly.
pub fn words(text: &str, case_sensitive: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_alphanumeric() {
            push_char(&mut current, c, case_sensitive);
        } else if (c == '\'' || c == '\u{2019}' || c == '-')
            && !current.is_empty()
            && chars.peek().map(|n| n.is_alphanumeric()).unwrap_or(false)
        {
            current.push(if c == '\u{2019}' { '\'' } else { c });
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn push_char(buf: &mut String, c: char, case_sensitive: bool) {
    if case_sensitive {
        buf.push(c);
    } else {
        buf.extend(c.to_lowercase());
    }
}

/// Consecutive two-word phrases, joined with a single space.
pub fn bigrams(words: &[String]) -> Vec<String> {
    words
        .windows(2)
        .map(|pair| format!("{} {}", pair[0], pair[1]))
        .collect()
}

/// Consecutive three-word phrases, joined with single spaces.
pub fn trigrams(words: &[String]) -> Vec<String> {
    words
        .windows(3)
        .map(|w| format!("{} {} {}", w[0], w[1], w[2]))
        .collect()
}

/// Individual characters (letters and digits only), as one-char strings.
pub fn characters(text: &str, case_sensitive: bool) -> Vec<String> {
    let mut out = Vec::new();
    for c in text.chars() {
        if c.is_alphanumeric() {
            let mut s = String::new();
            push_char(&mut s, c, case_sensitive);
            out.push(s);
        }
    }
    out
}

/// Count sentence-ending punctuation groups (`.`, `!`, `?`, `।`).
pub fn sentences(text: &str) -> usize {
    let mut count = 0;
    let mut in_terminator = false;
    for c in text.chars() {
        if matches!(c, '.' | '!' | '?' | '।') {
            if !in_terminator {
                count += 1;
                in_terminator = true;
            }
        } else if !c.is_whitespace() {
            in_terminator = false;
        }
    }
    count
}

/// Count paragraphs: blocks of text separated by blank lines.
pub fn paragraphs(text: &str) -> usize {
    text.split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_lowercases() {
        assert_eq!(
            words("Hello, HELLO world!", false),
            vec!["hello", "hello", "world"]
        );
        assert_eq!(words("Hello hello", true), vec!["Hello", "hello"]);
    }

    #[test]
    fn keeps_inner_apostrophes_and_hyphens() {
        assert_eq!(
            words("don't stop, well-known fact - really-", false),
            vec!["don't", "stop", "well-known", "fact", "really"]
        );
    }

    #[test]
    fn handles_unicode_and_numbers() {
        assert_eq!(words("ঢাকা 2026 café", false), vec!["ঢাকা", "2026", "café"]);
    }

    #[test]
    fn bigrams_and_characters() {
        let w = words("a b c", false);
        assert_eq!(bigrams(&w), vec!["a b", "b c"]);
        assert_eq!(characters("a B!", false), vec!["a", "b"]);
        let w = words("a b c d", false);
        assert_eq!(trigrams(&w), vec!["a b c", "b c d"]);
        assert!(trigrams(&words("a b", false)).is_empty());
    }

    #[test]
    fn counts_sentences_and_paragraphs() {
        assert_eq!(sentences("One. Two! Three? Wait... yes."), 5);
        assert_eq!(paragraphs("a\n\nb\n\n\nc"), 3);
        assert_eq!(paragraphs(""), 0);
    }
}
