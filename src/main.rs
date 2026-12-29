use std::{env, io};
mod modules;
use modules::{analyze, enums, interface, save, structs};

fn main() {
    let config = structs::Config::parse(&mut env::args().collect::<Vec<String>>());
    let mut input = String::new();

    match config {
        Ok(cfg) => match cfg.mode {
            enums::Mode::Default => println!("{}", interface::DEFAULT),
            enums::Mode::Text => match io::stdin().read_line(&mut input) {
                Ok(_) => {
                    let report = analyze::text_analyze(input, cfg.top);

                    match cfg.output_file {
                        Some(path) => save::save_report(report, &path),
                        None => println!("{report}"),
                    }
                }
                Err(e) => {
                    eprintln!("Error ocured: {}", e);
                    std::process::exit(1);
                }
            },
            enums::Mode::File => {
                let report = analyze::file_analyze(&cfg.input_file.unwrap(), cfg.top);

                match cfg.output_file {
                    Some(path) => save::save_report(report, &path),
                    None => println!("{report}"),
                }
            }
            enums::Mode::Help => {
                println!("{}{}", interface::LOGO, interface::HELP);
            }
        },
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
