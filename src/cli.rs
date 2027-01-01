//! Command-line parsing, hand-written to keep the crate dependency-free.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum OutputFormat {
    Text,
    Csv,
    Tsv,
    Json,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub files: Vec<String>,
    pub top: usize,
    pub min_length: usize,
    pub max_length: usize, // 0 = no limit
    pub min_count: usize,
    pub case_sensitive: bool,
    pub stopwords: bool,
    pub stopword_file: Option<String>,
    pub exclude: Vec<String>,
    pub bigrams: bool,
    pub trigrams: bool,
    pub chars: bool,
    pub summary_only: bool,
    pub alphabetical: bool,
    pub format: OutputFormat,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            files: Vec::new(),
            top: 20,
            min_length: 1,
            max_length: 0,
            min_count: 1,
            case_sensitive: false,
            stopwords: false,
            stopword_file: None,
            exclude: Vec::new(),
            bigrams: false,
            trigrams: false,
            chars: false,
            summary_only: false,
            alphabetical: false,
            format: OutputFormat::Text,
        }
    }
}

#[derive(Debug)]
pub enum CliError {
    Message(String),
    Help,
    Version,
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Message(m) => write!(f, "{m}"),
            CliError::Help => write!(f, "{}", usage()),
            CliError::Version => write!(f, "wordfreq {}", env!("CARGO_PKG_VERSION")),
        }
    }
}

pub fn usage() -> String {
    format!(
        "wordfreq {} - word frequency and text statistics\n\n\
         Usage: wordfreq [flags] [file ...]\n\
         Reads stdin when no file is given (or for the file \"-\").\n\n\
         Flags:\n\
         \x20 -n, --top N          show the N most frequent words (default 20, 0 = all)\n\
         \x20 --min-length N       ignore words shorter than N characters\n\
         \x20 --max-length N       ignore words longer than N characters (0 = no limit)\n\
         \x20 --min-count N        ignore words occurring fewer than N times\n\
         \x20 --case-sensitive     treat \"Word\" and \"word\" as different\n\
         \x20 --stopwords          drop common English stopwords\n\
         \x20 --stopword-file F    drop words listed in F (one per line)\n\
         \x20 --exclude WORD       drop one word (repeatable)\n\
         \x20 --bigrams            count two-word phrases instead of single words\n\
         \x20 --trigrams           count three-word phrases instead of single words\n\
         \x20 --chars              count characters instead of words\n\
         \x20 --alphabetical       sort alphabetically instead of by frequency\n\
         \x20 --summary            print only the summary statistics\n\
         \x20 --format FMT         output format: text (default), csv, tsv, json\n\
         \x20 -h, --help           show this help\n\
         \x20 -V, --version        show version\n\n\
         Examples:\n\
         \x20 wordfreq article.txt\n\
         \x20 wordfreq --top 50 --stopwords --min-length 3 book.txt\n\
         \x20 cat notes.md | wordfreq --bigrams --format csv",
        env!("CARGO_PKG_VERSION")
    )
}

fn parse_number(flag: &str, value: &str) -> Result<usize, CliError> {
    value
        .parse::<usize>()
        .map_err(|_| CliError::Message(format!("{flag}: '{value}' is not a non-negative number")))
}

pub fn parse_args(args: &[String]) -> Result<Options, CliError> {
    let mut opts = Options::default();
    let mut i = 0;
    let mut only_files = false;
    while i < args.len() {
        let arg = &args[i];
        if only_files || !arg.starts_with('-') || arg == "-" {
            opts.files.push(arg.clone());
            i += 1;
            continue;
        }
        // Support --flag=value as well as --flag value.
        let (flag, inline_value) = match arg.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (arg.clone(), None),
        };
        let mut take_value = |name: &str| -> Result<String, CliError> {
            if let Some(v) = &inline_value {
                return Ok(v.clone());
            }
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| CliError::Message(format!("{name} needs a value")))
        };
        match flag.as_str() {
            "-h" | "--help" => return Err(CliError::Help),
            "-V" | "--version" => return Err(CliError::Version),
            "--" => only_files = true,
            "-n" | "--top" => opts.top = parse_number("--top", &take_value("--top")?)?,
            "--min-length" => {
                opts.min_length = parse_number("--min-length", &take_value("--min-length")?)?
            }
            "--max-length" => {
                opts.max_length = parse_number("--max-length", &take_value("--max-length")?)?
            }
            "--min-count" => {
                opts.min_count = parse_number("--min-count", &take_value("--min-count")?)?
            }
            "--case-sensitive" => opts.case_sensitive = true,
            "--stopwords" => opts.stopwords = true,
            "--stopword-file" => opts.stopword_file = Some(take_value("--stopword-file")?),
            "--exclude" => opts.exclude.push(take_value("--exclude")?),
            "--bigrams" => opts.bigrams = true,
            "--trigrams" => opts.trigrams = true,
            "--chars" => opts.chars = true,
            "--alphabetical" => opts.alphabetical = true,
            "--summary" => opts.summary_only = true,
            "--format" => {
                opts.format = match take_value("--format")?.as_str() {
                    "text" => OutputFormat::Text,
                    "csv" => OutputFormat::Csv,
                    "tsv" => OutputFormat::Tsv,
                    "json" => OutputFormat::Json,
                    other => {
                        return Err(CliError::Message(format!(
                            "--format: unknown format '{other}' (use text, csv, tsv or json)"
                        )))
                    }
                };
            }
            other => return Err(CliError::Message(format!("unknown flag '{other}' (try --help)"))),
        }
        i += 1;
    }
    if opts.bigrams && opts.chars {
        return Err(CliError::Message(
            "--bigrams and --chars cannot be combined".to_string(),
        ));
    }
    if opts.trigrams && opts.chars {
        return Err(CliError::Message(
            "--trigrams and --chars cannot be combined".to_string(),
        ));
    }
    if opts.bigrams && opts.trigrams {
        return Err(CliError::Message(
            "--bigrams and --trigrams cannot be combined".to_string(),
        ));
    }
    Ok(opts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_flags_and_files() {
        let o = parse_args(&args(&["--top", "5", "--stopwords", "a.txt", "-"])).unwrap();
        assert_eq!(o.top, 5);
        assert!(o.stopwords);
        assert_eq!(o.files, vec!["a.txt", "-"]);
    }

    #[test]
    fn parses_inline_values() {
        let o = parse_args(&args(&["--top=7", "--format=json"])).unwrap();
        assert_eq!(o.top, 7);
        assert_eq!(o.format, OutputFormat::Json);
        assert_eq!(parse_args(&args(&["--format", "tsv"])).unwrap().format, OutputFormat::Tsv);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse_args(&args(&["--nope"])).is_err());
        assert!(parse_args(&args(&["--top", "many"])).is_err());
        assert!(parse_args(&args(&["--format", "yaml"])).is_err());
        assert!(parse_args(&args(&["--bigrams", "--chars"])).is_err());
        assert!(parse_args(&args(&["--bigrams", "--trigrams"])).is_err());
        assert!(parse_args(&args(&["--trigrams"])).unwrap().trigrams);
        assert_eq!(parse_args(&args(&["--max-length", "4"])).unwrap().max_length, 4);
        let o = parse_args(&args(&["--exclude", "cat", "--exclude=dog"])).unwrap();
        assert_eq!(o.exclude, vec!["cat", "dog"]);
    }
}
