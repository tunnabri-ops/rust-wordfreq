# rust-wordfreq

Word frequency and text statistics analyzer written in Rust, with no
external crates. Counts words, two-word phrases (bigrams) or characters,
filters stopwords, and reports as text, CSV, TSV or JSON. Unicode-aware
tokenization, so Bengali, Arabic and accented text work correctly.

## Install

```sh
cargo install --git https://github.com/tunnabri-ops/rust-wordfreq
```

Or build from source:

```sh
git clone https://github.com/tunnabri-ops/rust-wordfreq
cd rust-wordfreq
cargo build --release
./target/release/wordfreq --help
```

## Usage

```sh
wordfreq article.txt
wordfreq --top 50 --stopwords --min-length 3 book.txt
cat notes.md | wordfreq --bigrams
wordfreq --trigrams book.txt          # three-word phrases
wordfreq --format csv essay.txt > frequencies.csv
wordfreq --format tsv essay.txt > frequencies.tsv
wordfreq --format json essay.txt
wordfreq --summary essay.txt
wordfreq chapter1.txt chapter2.txt   # several files are combined
```

Example:

```text
$ echo "the cat sat on the mat. The cat was happy." | wordfreq --top 3
   1. the       3   30.0%
   2. cat       2   20.0%
   3. happy     1   10.0%

Summary
-------
bytes:            44
characters:       44
lines:            1
paragraphs:       1
sentences:        2
words:            10
unique words:     8
hapax legomena:   6
avg word length:  3.10
longest word:     happy
type-token ratio: 0.800
reading time:     0.1 min
```

## Flags

| Flag | Meaning |
|---|---|
| `-n, --top N` | show N most frequent terms (default 20, 0 = all) |
| `--min-length N` | ignore shorter words |
| `--max-length N` | ignore words longer than N (0 = no limit) |
| `--min-count N` | ignore terms below N occurrences |
| `--case-sensitive` | `Word` and `word` count separately |
| `--stopwords` | drop common English stopwords |
| `--stopword-file F` | drop words from a file (one per line, `#` comments) |
| `--exclude WORD` | drop one word (repeatable) |
| `--bigrams` | count two-word phrases |
| `--trigrams` | count three-word phrases |
| `--chars` | count characters instead of words |
| `--alphabetical` | sort A-Z instead of by frequency |
| `--summary` | summary statistics only |
| `--format FMT` | `text` (default), `csv`, `tsv` or `json` |

Ties in frequency are broken alphabetically, so output is stable and
diff-friendly.

## Development

```sh
cargo test
cargo clippy
```

## License

MIT
