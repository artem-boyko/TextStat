use std::env;
use std::process::exit;
mod modules;
use modules::{app, cli};

fn main() {
    let config = cli::Config::parse(&mut env::args().collect::<Vec<String>>());

    match app::run(config) {
        Ok(result) => println!("\n{}", result),
        Err(e) => {
            eprintln!("{}", e);
            exit(1);
        }
    }
}
