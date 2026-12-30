use crate::modules::cli::{Config, Mode};
use crate::modules::errors::InputError;
use crate::modules::{analysis, interface, save};
use std::io;

pub(crate) fn run(config: Result<Config, InputError>) -> Result<String, InputError> {
    let cfg = config?;

    let (report, output_file) = match cfg.mode {
        Mode::Default => return Ok(interface::DEFAULT.to_string()),

        Mode::Text(output) => {
            let mut input = String::new();

            io::stdin().read_line(&mut input)?;

            (analysis::text_analyze(input, cfg.top), output)
        }

        Mode::File(input, output) => (analysis::file_analyze(&input, cfg.top)?, output),

        Mode::Help => {
            return Ok(format!("{}{}", interface::LOGO, interface::HELP));
        }
    };

    match output_file {
        Some(path) => {
            save::save_report(&report, &path)?;

            let absolute = std::path::absolute(&path).unwrap_or_else(|_| path.into());

            Ok(format!("Analysis saved to {}", absolute.display()))
        }
        None => Ok(report.to_string()),
    }
}
