//! Frequency counting and summary statistics.

use std::collections::{HashMap, HashSet};

use crate::tokenize;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub term: String,
    pub count: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub bytes: usize,
    pub characters: usize,
    pub lines: usize,
    pub paragraphs: usize,
    pub sentences: usize,
    pub total_words: usize,
    pub unique_words: usize,
    pub hapax: usize, // words occurring exactly once
    pub avg_word_length: f64,
    pub longest_word: String,
    pub type_token_ratio: f64,
    pub reading_minutes: f64,
}

/// Count term frequencies, applying length/count filters and stopwords.
/// `terms` are the tokens to count (words, bigrams or characters);
/// `all_words` is the unfiltered word list used for the summary.
pub fn frequencies(
    terms: &[String],
    stopwords: &HashSet<String>,
    min_length: usize,
    min_count: usize,
) -> Vec<Entry> {
    frequencies_limited(terms, stopwords, min_length, 0, min_count)
}

/// Like `frequencies`, with an optional maximum term length (0 = no limit).
/// For phrases the length limit applies to each word in the phrase.
pub fn frequencies_limited(
    terms: &[String],
    stopwords: &HashSet<String>,
    min_length: usize,
    max_length: usize,
    min_count: usize,
) -> Vec<Entry> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for term in terms {
        if term.chars().count() < min_length {
            continue;
        }
        if max_length > 0 && term.split(' ').any(|w| w.chars().count() > max_length) {
            continue;
        }
        // For bigrams, drop the phrase if either word is a stopword.
        if term.split(' ').any(|w| stopwords.contains(w)) {
            continue;
        }
        *counts.entry(term.as_str()).or_insert(0) += 1;
    }
    let mut entries: Vec<Entry> = counts
        .into_iter()
        .filter(|(_, count)| *count >= min_count)
        .map(|(term, count)| Entry {
            term: term.to_string(),
            count,
        })
        .collect();
    sort_by_frequency(&mut entries);
    entries
}

/// Most frequent first; ties broken alphabetically for stable output.
pub fn sort_by_frequency(entries: &mut [Entry]) {
    entries.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.term.cmp(&b.term)));
}

pub fn sort_alphabetically(entries: &mut [Entry]) {
    entries.sort_by(|a, b| a.term.cmp(&b.term));
}

pub fn summarize(text: &str, all_words: &[String]) -> Summary {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut total_chars = 0usize;
    let mut longest = "";
    for word in all_words {
        *counts.entry(word.as_str()).or_insert(0) += 1;
        total_chars += word.chars().count();
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    let total = all_words.len();
    let unique = counts.len();
    Summary {
        bytes: text.len(),
        characters: text.chars().count(),
        lines: text.lines().count(),
        paragraphs: tokenize::paragraphs(text),
        sentences: tokenize::sentences(text),
        total_words: total,
        unique_words: unique,
        hapax: counts.values().filter(|&&c| c == 1).count(),
        avg_word_length: if total > 0 {
            total_chars as f64 / total as f64
        } else {
            0.0
        },
        longest_word: longest.to_string(),
        type_token_ratio: if total > 0 {
            unique as f64 / total as f64
        } else {
            0.0
        },
        // Average adult silent reading speed is roughly 200 wpm.
        reading_minutes: total as f64 / 200.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn counts_and_sorts() {
        let entries = frequencies(
            &terms(&["b", "a", "b", "c", "a", "b"]),
            &HashSet::new(),
            1,
            1,
        );
        assert_eq!(entries[0], Entry { term: "b".into(), count: 3 });
        assert_eq!(entries[1].term, "a");
        assert_eq!(entries[2].term, "c");
    }

    #[test]
    fn filters_apply() {
        let stop: HashSet<String> = ["the".to_string()].into_iter().collect();
        let entries = frequencies(&terms(&["the", "cat", "cat", "a", "dog"]), &stop, 2, 2);
        assert_eq!(entries, vec![Entry { term: "cat".into(), count: 2 }]);
    }

    #[test]
    fn bigram_stopword_filter() {
        let stop: HashSet<String> = ["the".to_string()].into_iter().collect();
        let entries = frequencies(&terms(&["the cat", "cat sat", "cat sat"]), &stop, 1, 1);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].term, "cat sat");
    }

    #[test]
    fn max_length_filter() {
        let entries = frequencies_limited(
            &terms(&["cat", "elephant", "cat", "dog"]),
            &HashSet::new(),
            1,
            3,
            1,
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0], Entry { term: "cat".into(), count: 2 });
    }

    #[test]
    fn summary_numbers() {
        let text = "One two two.\n\nThree three three!";
        let words = tokenize::words(text, false);
        let s = summarize(text, &words);
        assert_eq!(s.total_words, 6);
        assert_eq!(s.unique_words, 3);
        assert_eq!(s.hapax, 1);
        assert_eq!(s.sentences, 2);
        assert_eq!(s.paragraphs, 2);
        assert_eq!(s.longest_word, "three");
        assert!((s.type_token_ratio - 0.5).abs() < 1e-9);
    }
}
