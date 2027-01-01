//! Rendering results as text, CSV or JSON.

use crate::stats::{Entry, Summary};

fn percent(count: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        count as f64 * 100.0 / total as f64
    }
}

pub fn render_text(entries: &[Entry], total_terms: usize, summary: &Summary, summary_only: bool) -> String {
    let mut out = String::new();
    if !summary_only {
        let width = entries.iter().map(|e| e.term.chars().count()).max().unwrap_or(0);
        for (i, e) in entries.iter().enumerate() {
            out.push_str(&format!(
                "{:>4}. {:<width$} {:>6}  {:>5.1}%\n",
                i + 1,
                e.term,
                e.count,
                percent(e.count, total_terms),
                width = width
            ));
        }
        if entries.is_empty() {
            out.push_str("(no terms matched)\n");
        }
        out.push('\n');
    }
    out.push_str(&render_summary(summary));
    out
}

pub fn render_summary(s: &Summary) -> String {
    format!(
        "Summary\n\
         -------\n\
         bytes:            {}\n\
         characters:       {}\n\
         lines:            {}\n\
         paragraphs:       {}\n\
         sentences:        {}\n\
         words:            {}\n\
         unique words:     {}\n\
         hapax legomena:   {}\n\
         avg word length:  {:.2}\n\
         longest word:     {}\n\
         type-token ratio: {:.3}\n\
         reading time:     {:.1} min\n",
        s.bytes,
        s.characters,
        s.lines,
        s.paragraphs,
        s.sentences,
        s.total_words,
        s.unique_words,
        s.hapax,
        s.avg_word_length,
        if s.longest_word.is_empty() { "-" } else { &s.longest_word },
        s.type_token_ratio,
        s.reading_minutes
    )
}

pub fn render_csv(entries: &[Entry], total_terms: usize) -> String {
    let mut out = String::from("rank,term,count,percent\n");
    for (i, e) in entries.iter().enumerate() {
        out.push_str(&format!(
            "{},{},{},{:.2}\n",
            i + 1,
            csv_field(&e.term),
            e.count,
            percent(e.count, total_terms)
        ));
    }
    out
}

pub fn render_tsv(entries: &[Entry], total_terms: usize) -> String {
    let mut out = String::from("rank\tterm\tcount\tpercent\n");
    for (i, e) in entries.iter().enumerate() {
        // Terms never contain tabs (tokenizer splits on them), so no quoting.
        out.push_str(&format!(
            "{}\t{}\t{}\t{:.2}\n",
            i + 1,
            e.term,
            e.count,
            percent(e.count, total_terms)
        ));
    }
    out
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn render_json(entries: &[Entry], total_terms: usize, summary: &Summary) -> String {
    let mut out = String::from("{\n  \"terms\": [");
    for (i, e) in entries.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"term\": {}, \"count\": {}, \"percent\": {:.2}}}",
            json_string(&e.term),
            e.count,
            percent(e.count, total_terms)
        ));
    }
    if !entries.is_empty() {
        out.push_str("\n  ");
    }
    out.push_str(&format!(
        "],\n  \"summary\": {{\n\
         \x20   \"bytes\": {}, \"characters\": {}, \"lines\": {}, \"paragraphs\": {},\n\
         \x20   \"sentences\": {}, \"words\": {}, \"unique_words\": {}, \"hapax\": {},\n\
         \x20   \"avg_word_length\": {:.2}, \"longest_word\": {},\n\
         \x20   \"type_token_ratio\": {:.3}, \"reading_minutes\": {:.1}\n\
         \x20 }}\n}}\n",
        summary.bytes,
        summary.characters,
        summary.lines,
        summary.paragraphs,
        summary.sentences,
        summary.total_words,
        summary.unique_words,
        summary.hapax,
        summary.avg_word_length,
        json_string(&summary.longest_word),
        summary.type_token_ratio,
        summary.reading_minutes
    ));
    out
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Vec<Entry>, Summary) {
        (
            vec![
                Entry { term: "rust".into(), count: 3 },
                Entry { term: "go".into(), count: 1 },
            ],
            Summary { total_words: 4, unique_words: 2, ..Default::default() },
        )
    }

    #[test]
    fn text_report() {
        let (entries, summary) = sample();
        let out = render_text(&entries, 4, &summary, false);
        assert!(out.contains("rust"));
        assert!(out.contains("75.0%"));
        assert!(out.contains("unique words:     2"));
    }

    #[test]
    fn csv_and_json_reports() {
        let (entries, summary) = sample();
        let csv = render_csv(&entries, 4);
        assert!(csv.starts_with("rank,term,count,percent\n1,rust,3,75.00\n"));
        let json = render_json(&entries, 4, &summary);
        assert!(json.contains("\"term\": \"rust\""));
        assert!(json.contains("\"words\": 4"));
        let tsv = render_tsv(&entries, 4);
        assert!(tsv.starts_with("rank\tterm\tcount\tpercent\n1\trust\t3\t75.00\n"));
    }

    #[test]
    fn escaping() {
        assert_eq!(csv_field("a,\"b\""), "\"a,\"\"b\"\"\"");
        assert_eq!(json_string("a\"b\n"), "\"a\\\"b\\n\"");
    }
}
