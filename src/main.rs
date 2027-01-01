//! wordfreq - word frequency and text statistics analyzer.
//!
//! Counts words (or bigrams, or characters) in files or stdin, with
//! stopword filtering and text/CSV/JSON reports. No external crates.

mod cli;
mod report;
mod stats;
mod stopwords;
mod tokenize;

use std::collections::HashSet;
use std::io::{self, Read};
use std::process::ExitCode;

use cli::{CliError, Options, OutputFormat};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = match cli::parse_args(&args) {
        Ok(opts) => opts,
        Err(CliError::Help) => {
            println!("{}", cli::usage());
            return ExitCode::SUCCESS;
        }
        Err(CliError::Version) => {
            println!("wordfreq {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprintln!("wordfreq: {err}");
            return ExitCode::from(2);
        }
    };
    match run(&opts) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("wordfreq: {message}");
            ExitCode::from(1)
        }
    }
}

fn run(opts: &Options) -> Result<String, String> {
    let text = read_inputs(&opts.files)?;
    let mut stop: HashSet<String> = HashSet::new();
    if opts.stopwords {
        stop.extend(stopwords::builtin());
    }
    for word in &opts.exclude {
        if opts.case_sensitive {
            stop.insert(word.clone());
        } else {
            stop.insert(word.to_lowercase());
        }
    }
    if let Some(path) = &opts.stopword_file {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read stopword file '{path}': {e}"))?;
        stop.extend(stopwords::parse_list(&content));
    }

    let all_words = tokenize::words(&text, opts.case_sensitive);
    let terms: Vec<String> = if opts.chars {
        tokenize::characters(&text, opts.case_sensitive)
    } else if opts.trigrams {
        tokenize::trigrams(&all_words)
    } else if opts.bigrams {
        tokenize::bigrams(&all_words)
    } else {
        all_words.clone()
    };
    let total_terms = terms.len();

    let mut entries = stats::frequencies_limited(&terms, &stop, opts.min_length, opts.max_length, opts.min_count);
    if opts.alphabetical {
        stats::sort_alphabetically(&mut entries);
    }
    if opts.top > 0 && entries.len() > opts.top {
        entries.truncate(opts.top);
    }

    let summary = stats::summarize(&text, &all_words);
    Ok(match opts.format {
        OutputFormat::Text => report::render_text(&entries, total_terms, &summary, opts.summary_only),
        OutputFormat::Csv => report::render_csv(&entries, total_terms),
        OutputFormat::Tsv => report::render_tsv(&entries, total_terms),
        OutputFormat::Json => report::render_json(&entries, total_terms, &summary),
    })
}

/// Read and concatenate all inputs; "-" (or no files) means stdin.
fn read_inputs(files: &[String]) -> Result<String, String> {
    if files.is_empty() {
        return read_stdin();
    }
    let mut text = String::new();
    for file in files {
        if file == "-" {
            text.push_str(&read_stdin()?);
        } else {
            let content = std::fs::read_to_string(file)
                .map_err(|e| format!("cannot read '{file}': {e}"))?;
            text.push_str(&content);
        }
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    Ok(text)
}

fn read_stdin() -> Result<String, String> {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| format!("cannot read stdin: {e}"))?;
    Ok(buf)
}
