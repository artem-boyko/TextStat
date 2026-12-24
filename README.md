# TextStat

A lightweight command-line tool for text analysis, written in Rust. Analyze one line of text or a UTF-8 file, then view the report in your terminal or save it to a new file.

I'm building TextStat to learn Rust. The project is under development.

## Quick start

With Rust and Cargo installed, run this command from the folder containing `Cargo.toml`.

```sh
cargo run -- -t
```

Type `Привіт, Rust! Привіт!` and press Enter. The report includes the cleaned word list, summary statistics, and a frequency table.

```text
Words: ["Привіт", "Rust", "Привіт"]

[Statistics]
 Total words    : 3
 Unique words   : 2
 Characters     : 19 (excluding whitespace)
 Longest word   : Привіт

[Word Frequency]
 привіт         : 2
 rust           : 1
```

The order of the frequency rows may vary.

## Usage

| Command | What it does |
| --- | --- |
| `cargo run -- -t` | Read one line from standard input. |
| `cargo run -- -f book.txt` | Analyze a file and print the report. |
| `cargo run -- -f book.txt report.txt` | Save the report to a new file. |
| `cargo run -- -h` | Show help and examples. |

The long forms are `--text`, `--file`, and `--help`. Use lowercase `.txt` extensions for both files. Choose a new output filename each time. Put paths with spaces in quotes.

```sh
cargo run -- --file "my exemple.txt" "my report.txt"
```

## How counting works

- TextStat splits words at whitespace, strips common punctuation from both ends, and skips empty results.
- It groups words by their lowercase spelling and treats `’`, `ʼ`, and `'` as the same apostrophe.
- The character count includes punctuation and excludes whitespace. It counts Unicode scalar values, so a Cyrillic letter counts as one character.
- If several words share the maximum length, the first one wins.

## Optional installation

To run `textstat` from any directory, install it from the project root and make sure Cargo's binary directory is on your `PATH`.

```sh
cargo install --path .
textstat --help
textstat -f example.txt report.txt
```
