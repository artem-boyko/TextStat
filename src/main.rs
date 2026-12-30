use std::env;
use std::process::exit;
mod modules;
use modules::{app, cli};

fn main() {
    let config = cli::Config::parse(env::args().collect());

    match app::run(config) {
        Ok(result) => println!("\n{}", result),
        Err(e) => {
            eprintln!("{}", e);
            exit(1);
        }
    }
}
