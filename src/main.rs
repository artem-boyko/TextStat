use std::{
    collections::HashMap,
    env,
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
    frequency: HashMap<String, usize>,
}

impl Report {
    fn show_v1(&self) -> String {
        let mut text = String::new();

        text.push_str(&format!("{} Input {} \n\n{}\n", "=".repeat(15), "=".repeat(15), self.input));
        text.push_str(&format!("\n{} TextStat Report {}\n\n", "=".repeat(10), "=".repeat(10)));
        text.push_str(&format!("Words: {:?}\n\n", self.words));

        text.push_str("[Statistics]\n");
        text.push_str(&format!(" Total words\t: {}\n", self.word_count));
        text.push_str(&format!(" Unique words\t: {}\n", self.unique_words));
        text.push_str(&format!(" Characters\t: {} (excluding whitespace)\n", self.char_count));
        text.push_str(&format!(" Longest word\t: {}\n", self.longest_word));

        text.push_str("\n[Word Frequency]\n");

        for (w, c) in &self.frequency {
            text.push_str(&format!(" {w:<15}: {c}\n"));
        }

        text.push_str(&format!("\n{}\n", "=".repeat(37)));

        text
    }
}

fn main() {
    let cmd: Vec<String> = env::args().collect();

    if cmd.len() > 1 {
        let flag = &cmd[1];

        if flag == "-h" || flag == "--help" {
            println!(r#"
                {LOGO}
Usage:
    textstat (-t | --text)
    textstat (-f | --file) <input.txt> [<output.txt>]
    textstat (-h | --help)

Options:
    -t, --text    Read one line from standard input and print the report.
    -f, --file    Analyze a UTF-8 text file.
    -h, --help    Show this help message and exit.

Files:
    <input.txt>   Path to the file you want to analyze.
    <output.txt>  Optional path for a new report. Existing files are never overwritten.
                    Omit this path to print the report in the terminal.

Examples:
    textstat -t
    textstat -f book.txt
    textstat -f book.txt report.txt
    textstat --file "my notes.txt" "my report.txt"   
            "#)
        } else if flag == "-t" || flag == "--text" {
            let mut input = String::new();

            io::stdin().read_line(&mut input).expect("Error");
            let report = text_analyze(input.trim().replace(['’', 'ʼ'], "'"));
            println!("\n{}", report.show_v1());
        } else if flag == "-f" || flag == "--file"{
            if !cmd[2].ends_with(".txt") {
                eprintln!("The file must have the extension .txt");
                std::process::exit(1);
            }

            if cmd.len() < 3 {
                eprintln!("Wrong arguments");
                std::process::exit(1);
            }
    
            let report = file_analyze(&cmd[2]);

            if cmd.len() == 4 && cmd[3].ends_with(".txt") {
                save_report(report, &cmd[3]);
            } else {
                println!("{}", report.show_v1());
            }
        } else {
            println!("I can't find a flag like that. Bye-bye");
        }
    } else {
        println!("Usage:
    textstat (-t | --text)
    textstat (-f | --file) <input.txt> [<output.txt>]
    textstat (-h | --help)

Try 'textstat --help' for more information.
        ");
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

fn file_analyze(path: &String) -> Report {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            match e.kind() {
                ErrorKind::NotFound => {
                    eprintln!("File not found. Please check the file path or verify that the file exists");
                },
                _ => eprintln!("Error occurred: {e}")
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
        },
        Err(e) => match e.kind() {
            ErrorKind::NotFound => {
                let mut file = match File::create(path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("Error occurred: {e}");
                        std::process::exit(1);
                    }
                };
                
                match file.write_all(report.show_v1().as_bytes()) {
                    Ok(_) => println!("File successfully saved"),
                    Err(e) => eprintln!("Error occurred: {e}")
                }
            }   
            _ => eprintln!("Error occurred: {e}")
        }
    };
}