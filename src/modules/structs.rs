use super::enums::Mode;
use std::fmt::{self, Display, Formatter};

pub struct Config {
    pub mode: Mode,
    pub input_file: Option<String>,
    pub output_file: Option<String>,
    pub top: usize,
}

pub struct Report {
    pub input: String,
    pub words: Vec<String>,
    pub word_count: usize,
    pub char_count: usize,
    pub unique_words: usize,
    pub longest_word: String,
    pub frequency: Vec<(u64, String)>,
    pub top: usize,
}

impl Config {
    pub fn parse(args: &mut Vec<String>) -> Result<Config, String> {
        let mut cfg = Config {
            mode: Mode::Default,
            input_file: None,
            output_file: None,
            top: 5,
        };

        let wrong_arg = "Error wrong argument".to_string();
        let wrong_ext = "The file must have the extension .txt".to_string();

        if let Some(i) = args.iter().position(|x| x == "--top") {
            match args.get(i + 1) {
                Some(top) => match top.parse::<usize>() {
                    Ok(n) => {
                        if n > 0 {
                            cfg.top = n;
                            args.remove(i);
                            args.remove(i);
                        } else {
                            return Err(wrong_arg);
                        }
                    }
                    Err(_) => return Err(wrong_arg),
                },
                None => return Err(wrong_arg),
            }
        };

        match args.len() {
            1 => {}
            2 => {
                if args[1] == "-t" || args[1] == "--text" {
                    cfg.mode = Mode::Text;
                } else if args[1] == "-h" || args[1] == "--help" {
                    cfg.mode = Mode::Help;
                } else {
                    return Err(wrong_arg);
                }
            }
            3 => {
                if args[2].ends_with(".txt") {
                    if args[1] == "-t" || args[1] == "--text" {
                        cfg.mode = Mode::Text;
                        cfg.output_file = Some(args[2].to_string());
                    } else if args[1] == "-f" || args[1] == "--file" {
                        cfg.mode = Mode::File;
                        cfg.input_file = Some(args[2].to_string());
                    } else {
                        return Err(wrong_arg);
                    }
                } else {
                    return Err(wrong_ext);
                }
            }
            4 => {
                if args[2].ends_with(".txt") && args[3].ends_with(".txt") {
                    if args[1] == "-f" || args[1] == "--file" {
                        cfg.mode = Mode::File;
                        cfg.input_file = Some(args[2].to_string());
                        cfg.output_file = Some(args[3].to_string());
                    } else {
                        return Err(wrong_arg);
                    }
                } else {
                    return Err(wrong_ext);
                }
            }
            _ => {
                return Err(wrong_arg);
            }
        };

        Ok(cfg)
    }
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
