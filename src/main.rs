use std::{
    collections::HashMap,
    env,
    fmt::{Display, Formatter, Result},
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

struct Report {
    input: String,
    words: Vec<String>,
    word_count: usize,
    char_count: usize,
    unique_words: usize,
    longest_word: String,
    frequency: Vec<(u64, String)>,
}

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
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

        writeln!(f, "\n[Top {} Words]", self.frequency.len().min(5))?;

        for (index, data) in self.frequency.iter().take(5).enumerate() {
            writeln!(f, " {}. {:<15}: {}", index + 1, data.1, data.0)?;
        }

        writeln!(f, "\n{}", "=".repeat(37))?;

        Ok(())
    }
}

fn main() {
    let cmd: Vec<String> = env::args().collect();

    if cmd.len() > 1 {
        let flag = &cmd[1];

        if flag == "-h" || flag == "--help" {
            println!(
                r#"
                {LOGO}
Usage:
    textstat (-t | --text) [<output.txt>]
    textstat (-f | --file) <input.txt> [<output.txt>]
    textstat (-h | --help)

Options:
    -t, --text    Analyze one line of text from standard input.
    -f, --file    Analyze a UTF-8 text file.
    -h, --help    Show this help message and exit.

Files:
    <input.txt>   Path to the file you want to analyze.
    <output.txt>  Optional path for a new report. Existing files are never overwritten.
                    Omit this path to print the report in the terminal.

Examples:
    textstat -t
    textstat -t report.txt
    textstat -f example.txt
    textstat -f example.txt report.txt
    textstat --file "my example.txt" "my report.txt"   
            "#
            )
        } else if flag == "-t" || flag == "--text" {
            let mut input = String::new();

            io::stdin().read_line(&mut input).expect("Error");
            let report = text_analyze(input.trim().replace(['’', 'ʼ'], "'"));

            if cmd.len() == 3 {
                if !cmd[2].ends_with(".txt") {
                    eprintln!("The file must have the extension .txt");
                    std::process::exit(1);
                }
                save_report(report, &cmd[2]);
            } else {
                println!("\n{}", report);
            }
        } else if flag == "-f" || flag == "--file" {
            if cmd.len() < 3 {
                eprintln!("Wrong arguments");
                std::process::exit(1);
            }

            if !cmd[2].ends_with(".txt") {
                eprintln!("The file must have the extension .txt");
                std::process::exit(1);
            }

            let report = file_analyze(&cmd[2]);

            if cmd.len() == 4 {
                if !cmd[3].ends_with(".txt") {
                    eprintln!("The file must have the extension .txt");
                    std::process::exit(1);
                }
                save_report(report, &cmd[3]);
            } else {
                println!("{}", report);
            }
        } else {
            println!("I can't find a flag like that. Bye-bye");
        }
    } else {
        println!(
            "Usage:
    textstat (-t | --text) [<output.txt>]
    textstat (-f | --file) <input.txt> [<output.txt>]
    textstat (-h | --help)

Try 'textstat --help' for more information.
        "
        );
    }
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
    }
}

fn file_analyze(path: &String) -> Report {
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
        Ok(_) => text_analyze(fdata.trim().replace(['’', 'ʼ'], "'")),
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
