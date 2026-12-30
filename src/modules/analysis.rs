use super::errors::InputError;
use crate::modules::errors::InputError::SomeError;
use crate::modules::report::Report;
use std::{
    collections::HashMap,
    fs::File,
    io::{ErrorKind, Read},
};

pub(super) fn text_analyze(input: String, top: usize) -> Report {
    let mut clean_words: Vec<String> = Vec::new();
    let mut char_count = 0;

    for w in input.trim().replace(['’', 'ʼ'], "'").split_whitespace() {
        char_count += w.chars().count();
        let clean = w.trim_matches(['!', ',', '.', '?', '|', '\\', '/', ':', ';', '"']);

        if !clean.is_empty() {
            clean_words.push(clean.to_owned());
        }
    }

    let mut longest: &str = "";
    let mut map = HashMap::<String, u64>::new();

    for el in &clean_words {
        if el.chars().count() > longest.chars().count() {
            longest = el;
        }

        let count = map.entry(el.to_lowercase()).or_insert(0);
        *count += 1;
    }

    let word_count = clean_words.len();
    let longest_word = longest.to_owned();
    let unique_words = map.len();

    let mut frequency: Vec<(u64, String)> =
        map.into_iter().map(|(word, count)| (count, word)).collect();

    frequency.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    Report {
        input,
        words: clean_words,
        word_count,
        char_count,
        longest_word,
        unique_words,
        frequency,
        top,
    }
}

pub(super) fn file_analyze(path: &str, top: usize) -> Result<Report, InputError> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => match e.kind() {
            ErrorKind::NotFound => return Err(InputError::FileNotFound),
            _ => return Err(SomeError(e.to_string())),
        },
    };

    let mut fdata = String::new();

    match file.read_to_string(&mut fdata) {
        Ok(_) => Ok(text_analyze(fdata, top)),
        Err(e) => Err(SomeError(e.to_string())),
    }
}
