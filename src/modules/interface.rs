pub(super) const LOGO: &str = r"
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

pub(super) const HELP: &str = r#"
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

pub(super) const DEFAULT: &str = r"Usage:
    textstat (-t | --text) [<output.txt>] [--top <N>]
    textstat (-f | --file) <input.txt> [<output.txt>] [--top <N>]
    textstat (-h | --help)

Try 'textstat --help' for more information.";
