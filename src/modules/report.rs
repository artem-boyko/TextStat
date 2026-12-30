use std::fmt;
use std::fmt::{Display, Formatter};

pub(super) struct Report {
    pub(super) input: String,
    pub(super) words: Vec<String>,
    pub(super) word_count: usize,
    pub(super) char_count: usize,
    pub(super) unique_words: usize,
    pub(super) longest_word: String,
    pub(super) frequency: Vec<(u64, String)>,
    pub(super) top: usize,
}

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{} Input {} \n\n{}",
            "=".repeat(15),
            "=".repeat(15),
            self.input
        )?;
        writeln!(
            f,
            "\n{} TextStat Report {}\n",
            "=".repeat(10),
            "=".repeat(10)
        )?;
        writeln!(f, "Words: {:?}\n", self.words)?;

        writeln!(f, "[Statistics]")?;
        writeln!(f, " Total words\t: {}", self.word_count)?;
        writeln!(f, " Unique words\t: {}", self.unique_words)?;
        writeln!(
            f,
            " Characters\t: {} (excluding whitespace)",
            self.char_count
        )?;
        writeln!(f, " Longest word\t: {}", self.longest_word)?;

        writeln!(f, "\n[Top {} Words]", self.top.min(self.unique_words))?;

        for (index, data) in self.frequency.iter().take(self.top).enumerate() {
            writeln!(f, " {}. {:<15}: {}", index + 1, data.1, data.0)?;
        }

        writeln!(f, "\n{}", "=".repeat(37))?;

        Ok(())
    }
}
