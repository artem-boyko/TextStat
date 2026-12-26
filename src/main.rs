use std::{
    collections::HashMap,
    env,
    fmt::{self, Display, Formatter},
    fs::File,
    io::{self, ErrorKind, Read, Write},
};

const LOGO: &str = r"
 ________                     __             ______    __                  __     
/        |                   /  |           /      \  /  |                /  |    
$$$$$$$$/______   __    __  _$$ |_         /$$$$$$  |_$$ |_     ______   _$$ |_   
   $$ | /      \ /  \  /  |/ $$   |        $$ \__$$// $$   |   /      \ / $$   |  
   $$ |/$$$$$$  |$$  \/$$/ $$$$$$/         $$      \$$$$$$/    $$$$$$  |$$$$$$/   
   $$ |$$    $$ | $$  $$<    $$ | __        $$$$$$  | $$ | __  /    $$ |  $$ | __ 
   $$ |$$$$$$$$/  /$$$$  \   $$ |/  |      /  \__$$ | $$ |/  |/$$$$$$$ |  $$ |/  |
   $$ |$$       |/$$/ $$  |  $$  $$/       $$    $$/  $$  $$/ $$    $$ |  $$  $$/ 
   $$/  $$$$$$$/ $$/   $$/    $$$$/         $$$$$$/    $$$$/   $$$$$$$/    $$$$/  
";

const HELP: &str = r#"
TextStat - Analyze text and count word frequencies.

Usage:
    textstat (-t | --text) [<output.txt>] [--top <N>]
    textstat (-f | --file) <input.txt> [<output.txt>] [--top <N>]
    textstat (-h | --help)

Options:
    -t, --text    Read one line from standard input.
    -f, --file    Read a UTF-8 text file.
    --top <N>     Show up to N words, most frequent first.
                  N must be a positive integer. Default is 5.
    -h, --help    Show this help message and exit.

Output:
    Omit <output.txt> to print the report in the terminal.
    To save the report, specify a new .txt file.

Examples:
    textstat -t
    textstat -t report.txt --top 3
    textstat -f book.txt --top 10
    textstat --file "my notes.txt" "my report.txt" --top 20"#;

const DEFAULT: &str = r"Usage:
    textstat (-t | --text) [<output.txt>] [--top <N>]
    textstat (-f | --file) <input.txt> [<output.txt>] [--top <N>]
    textstat (-h | --help)

Try 'textstat --help' for more information.";

enum Mode {
    Default,
    Text,
    File,
    Help,
}

struct Config {
    mode: Mode,
    input_file: Option<String>,
    output_file: Option<String>,
    top: usize,
}

impl Config {
    fn parse(args: &mut Vec<String>) -> Result<Config, String> {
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

struct Report {
    input: String,
    words: Vec<String>,
    word_count: usize,
    char_count: usize,
    unique_words: usize,
    longest_word: String,
    frequency: Vec<(u64, String)>,
    top: usize,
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

fn main() {
    let config = Config::parse(&mut env::args().collect::<Vec<String>>());
    let mut input = String::new();

    match config {
        Ok(cfg) => match cfg.mode {
            Mode::Default => println!("{DEFAULT}"),
            Mode::Text => match io::stdin().read_line(&mut input) {
                Ok(_) => {
                    let report = text_analyze(input, cfg.top);

                    match cfg.output_file {
                        Some(path) => save_report(report, &path),
                        None => println!("{report}"),
                    }
                }
                Err(e) => {
                    eprintln!("Error ocured: {}", e);
                    std::process::exit(1);
                }
            },
            Mode::File => {
                let report = file_analyze(&cfg.input_file.unwrap(), cfg.top);

                match cfg.output_file {
                    Some(path) => save_report(report, &path),
                    None => println!("{report}"),
                }
            }
            Mode::Help => {
                println!("{LOGO}{HELP}");
            }
        },
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

fn text_analyze(input: String, top: usize) -> Report {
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

fn file_analyze(path: &String, top: usize) -> Report {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            match e.kind() {
                ErrorKind::NotFound => {
                    eprintln!(
                        "File not found. Please check the file path or verify that the file exists"
                    );
                }
                _ => eprintln!("Error occurred: {e}"),
            }
            std::process::exit(1);
        }
    };

    let mut fdata = String::new();

    match file.read_to_string(&mut fdata) {
        Ok(_) => text_analyze(fdata, top),
        Err(e) => {
            eprintln!("Error occurred: {e}");
            std::process::exit(1);
        }
    }
}

fn save_report(report: Report, path: &String) {
    match File::open(path) {
        Ok(_) => {
            eprintln!("A file with this name already exists");
            std::process::exit(1);
        }
        Err(e) => match e.kind() {
            ErrorKind::NotFound => {
                let mut file = match File::create(path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("Error occurred: {e}");
                        std::process::exit(1);
                    }
                };

                match write!(file, "{report}") {
                    Ok(()) => println!("File successfully saved"),
                    Err(e) => eprintln!("Error occurred: {e}"),
                }
            }
            _ => eprintln!("Error occurred: {e}"),
        },
    };
}
