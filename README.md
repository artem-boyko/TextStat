# TextStat

A lightweight command-line tool for text analysis, written in Rust. Analyze a single line or a UTF-8 text file to see word counts, the longest word, and the five most frequent words. In file mode, you can also save the report.

I'm building TextStat to learn Rust. The project is under development.

## Quick start

With Rust and Cargo installed, run this command from the folder containing `Cargo.toml`.

```sh
cargo run -- -t
```

Type `zoo Rust cat dog ZOO ant bee fox RUST owl` and press Enter. After the input and the cleaned word list, you’ll see these statistics.

```text
[Statistics]
 Total words    : 10
 Unique words   : 8
 Characters     : 32 (excluding whitespace)
 Longest word   : Rust

[Top 5 Words]
 1. rust           : 2
 2. zoo            : 2
 3. ant            : 1
 4. bee            : 1
 5. cat            : 1
```

TextStat ranks words by frequency, highest first. Ties are sorted lexicographically by lowercase spelling, so `rust` comes before `zoo` even though `zoo` appears first in the input. If there are fewer than five distinct words, the report lists them all.

## Usage

| Command | What it does |
| --- | --- |
| `cargo run -- -t` | Read one line from standard input. |
| `cargo run -- -f book.txt` | Analyze a file and print the report. |
| `cargo run -- -f book.txt report.txt` | Save the report to a new file. |
| `cargo run -- -h` | Show help and examples. |

The long forms are `--text`, `--file`, and `--help`. Use lowercase `.txt` extensions for both files. Choose a new output filename each time. Put paths with spaces in quotes.

```sh
cargo run -- --file "my notes.txt" "my report.txt"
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
textstat -f book.txt report.txt
```

To update the installed command after changing the code, run this from the project root.

```sh
cargo install --path . --force
```
