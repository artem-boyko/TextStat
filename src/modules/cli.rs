use super::errors::InputError;

pub(super) enum Mode {
    Default,
    Text(Option<String>),
    File(String, Option<String>),
    Help,
}

pub(crate) struct Config {
    pub(super) mode: Mode,
    pub(super) top: usize,
}

impl Config {
    pub(crate) fn parse(mut args: Vec<String>) -> Result<Config, InputError> {
        let top = if let Some(i) = args.iter().position(|x| x == "--top") {
            let top = args.get(i + 1).ok_or(InputError::InvalidParameters)?;
            let n = top
                .parse::<usize>()
                .map_err(|_| InputError::InvalidParameters)?;

            if n == 0 {
                return Err(InputError::InvalidParameters);
            }

            args.remove(i);
            args.remove(i);

            Some(n)
        } else {
            None
        };

        let mode = match args.as_slice() {
            [_] if top.is_none() => Mode::Default,
            [_, flag] if flag == "-t" || flag == "--text" => Mode::Text(None),
            [_, flag] if top.is_none() && (flag == "-h" || flag == "--help") => Mode::Help,
            [_, flag, output_path] if flag == "-t" || flag == "--text" => {
                Mode::Text(Some(validate_path(output_path)?))
            }
            [_, flag, input_path] if flag == "-f" || flag == "--file" => {
                Mode::File(validate_path(input_path)?, None)
            }
            [_, flag, input_path, output_path] if flag == "-f" || flag == "--file" => Mode::File(
                validate_path(input_path)?,
                Some(validate_path(output_path)?),
            ),
            _ => return Err(InputError::InvalidParameters),
        };

        Ok(Config {
            mode,
            top: top.unwrap_or(5),
        })
    }
}

fn validate_path(path: &str) -> Result<String, InputError> {
    if !path.ends_with(".txt") {
        return Err(InputError::IncorrectFileExtension);
    }

    Ok(path.to_owned())
}
