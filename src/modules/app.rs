use crate::modules::cli::{Config, Mode};
use crate::modules::errors::InputError;
use crate::modules::{analysis, interface, save};
use std::io;

pub(crate) fn run(config: Result<Config, InputError>) -> Result<String, InputError> {
    let cfg = config?;

    let report = match cfg.mode {
        Mode::Default => return Ok(interface::DEFAULT.to_string()),

        Mode::Text => {
            let mut input = String::new();

            io::stdin()
                .read_line(&mut input)
                .map_err(|e| InputError::SomeError(e.to_string()))?;

            analysis::text_analyze(input, cfg.top)
        }

        Mode::File(input_file) => analysis::file_analyze(&input_file, cfg.top)?,

        Mode::Help => {
            return Ok(format!("{}{}", interface::LOGO, interface::HELP));
        }
    };

    match cfg.output_file {
        Some(path) => {
            save::save_report(&report, &path)?;

            let absolute =
                std::path::absolute(&path).map_err(|e| InputError::SomeError(e.to_string()))?;

            Ok(format!("Analysis saved to {}", absolute.display()))
        }
        None => Ok(report.to_string()),
    }
}
