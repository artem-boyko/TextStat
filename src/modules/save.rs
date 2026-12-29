use super::structs::Report;
use std::{
    fs::File,
    io::{ErrorKind, Write},
};

pub fn save_report(report: Report, path: &String) {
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
