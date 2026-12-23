use std::collections::HashMap;
use std::io;

struct Report {
    input: String,
    words: Vec<String>,
    word_count: usize,
    char_count: usize,
    unique_words: usize,
    longest_word: String,
    frequency: HashMap<String, usize>,
}

impl Report {
    fn show(&self) {
        println!("Input: {}", self.input);
        println!("\n{} TextStat Report {}\n", "=".repeat(10), "=".repeat(10));
        println!("Words: {:?}\n", self.words);
        println!("[Statistics]");
        println!(" Total words\t: {}", self.word_count);
        println!(" Unique words\t: {}", self.unique_words);
        println!(" Characters\t: {} (excluding whitespace)", self.char_count);
        println!(" Longest word\t: {} ", self.longest_word);
        println!("\n[Word Frequency]");

        for (w, c) in &self.frequency {
            println!(" {}\t: {}", w, c);
        }
        println!("\n{}", "=".repeat(37));
    }
}

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Error");
    let report = text_analyze(input.trim().replace(['’', 'ʼ'], "'"));

    report.show();
}

fn text_analyze(input: String) -> Report {
    let mut clean_words: Vec<String> = Vec::new();
    let mut char_count = 0;

    for w in input.split_whitespace() {
        char_count += w.chars().count();
        let clean = w.trim_matches(['!', ',', '.', '?', '|', '\\', '/', ':', ';', '"']);

        if !clean.is_empty() {
            clean_words.push(clean.to_owned());
        }
    }

    let mut longest: &str = "";
    let mut map = HashMap::new();
    for el in &clean_words {
        if el.chars().count() > longest.chars().count() {
            longest = el;
        }
        let count = map.entry(el.to_lowercase()).or_insert(0);
        *count += 1;
    }

    let word_count = clean_words.len();
    let longest_word = longest.to_owned();

    Report {
        input,
        words: clean_words,
        word_count,
        char_count,
        longest_word,
        unique_words: map.len(),
        frequency: map,
    }
}