//! Built-in English stopwords plus user-supplied lists.

use std::collections::HashSet;

/// The most common English function words. Kept deliberately small and
/// obvious; use --stopword-file for a domain-specific list.
pub const ENGLISH_STOPWORDS: &[&str] = &[
    "a", "about", "above", "after", "again", "all", "am", "an", "and", "any", "are", "as", "at",
    "be", "because", "been", "before", "being", "below", "between", "both", "but", "by", "could",
    "did", "do", "does", "doing", "down", "during", "each", "few", "for", "from", "further",
    "had", "has", "have", "having", "he", "her", "here", "hers", "him", "his", "how", "i", "if",
    "in", "into", "is", "it", "its", "just", "me", "more", "most", "my", "no", "nor", "not",
    "now", "of", "off", "on", "once", "only", "or", "other", "our", "out", "over", "own", "same",
    "she", "should", "so", "some", "such", "than", "that", "the", "their", "them", "then",
    "there", "these", "they", "this", "those", "through", "to", "too", "under", "until", "up",
    "very", "was", "we", "were", "what", "when", "where", "which", "while", "who", "whom", "why",
    "will", "with", "you", "your",
];

pub fn builtin() -> HashSet<String> {
    ENGLISH_STOPWORDS.iter().map(|w| w.to_string()).collect()
}

/// Parse a stopword file: one word per line, `#` starts a comment,
/// blank lines are ignored, matching is case-insensitive.
pub fn parse_list(content: &str) -> HashSet<String> {
    content
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_contains_common_words() {
        let set = builtin();
        assert!(set.contains("the"));
        assert!(set.contains("and"));
        assert!(!set.contains("rust"));
    }

    #[test]
    fn parses_user_list() {
        let set = parse_list("Foo\n# comment\nbar # trailing\n\nBAZ\n");
        assert_eq!(set.len(), 3);
        assert!(set.contains("foo") && set.contains("bar") && set.contains("baz"));
    }
}
