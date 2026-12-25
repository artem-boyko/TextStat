# TextStat

TextStat is a small Rust CLI that analyzes a single line of text or a UTF-8 file. Both modes can print the report in your terminal or save it to a new `.txt` file.

I'm building TextStat to learn Rust. The project is under development.

## Quick start

With Rust and Cargo installed, run this command from the folder containing `Cargo.toml`.

```sh
cargo run -- -t
```

Type `zoo Rust cat dog ZOO ant bee fox RUST owl` and press Enter. After the input and the cleaned word list, you'll see these statistics.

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

## Usage

Run the commands below from the project root. If you've installed TextStat, replace `cargo run --` with `textstat`.

| Input | Print the report | Save the report |
| --- | --- | --- |
| One line from standard input | `cargo run -- -t` | `cargo run -- -t report.txt` |
| A UTF-8 file | `cargo run -- -f example.txt` | `cargo run -- -f example.txt report.txt` |

With `-t`, the optional filename is the **output** path. Run the command, type your text, and press Enter. With `-f`, the first path is the **input** and the optional second path is the **output**.

Use lowercase `.txt` extensions and choose a new filename for each report. TextStat refuses to overwrite an existing report. Quote paths that contain spaces.

```sh
cargo run -- --text "line report.txt"
cargo run -- --file "my notes.txt" "file report.txt"
```

Use `cargo run -- --help` or `cargo run -- -h` to see all options.

## How counting works

- TextStat splits the input on whitespace, strips common punctuation from both ends of each word, and skips empty results.
- It counts words case-insensitively and treats `’`, `ʼ`, and `'` as the same apostrophe.
- The character count includes punctuation and excludes whitespace. TextStat counts Unicode scalar values, so each Cyrillic letter counts as one character.
- If several words share the maximum length, the report shows the first one.
- The ranking shows up to five distinct words, most frequent first. Ties use lexicographic order after lowercasing. In the example, `rust` ranks above `zoo` even though `zoo` appears first.

## Optional installation

To run TextStat from any directory, install it from the project root and make sure Cargo's binary directory is on your `PATH`.

```sh
cargo install --path .
textstat --help
```

After editing the source code, you can rebuild and reinstall the command from the project root.

```sh
cargo install --path . --force
```
