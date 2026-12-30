use super::errors::InputError;

pub(super) enum Mode {
    Default,
    Text,
    File(String),
    Help,
}

pub(crate) struct Config {
    pub(super) mode: Mode,
    pub(super) output_file: Option<String>,
    pub(super) top: usize,
}

impl Config {
    pub(crate) fn parse(args: &mut Vec<String>) -> Result<Config, InputError> {
        let mut cfg = Config {
            mode: Mode::Default,
            output_file: None,
            top: 5,
        };

        if let Some(i) = args.iter().position(|x| x == "--top") {
            match args.get(i + 1) {
                Some(top) => match top.parse::<usize>() {
                    Ok(n) => {
                        if n > 0 {
                            cfg.top = n;
                            args.remove(i);
                            args.remove(i);
                        } else {
                            return Err(InputError::InvalidParameters);
                        }
                    }
                    Err(_) => return Err(InputError::InvalidParameters),
                },
                None => return Err(InputError::InvalidParameters),
            }
        };

        match args.len() {
            1 => {}
            2 => {
                if args[1] == "-t" || args[1] == "--text" {
                    cfg.mode = Mode::Text;
                } else if args[1] == "-h" || args[1] == "--help" {
                    cfg.mode = Mode::Help;
                } else {
                    return Err(InputError::InvalidParameters);
                }
            }
            3 => {
                if args[2].ends_with(".txt") {
                    if args[1] == "-t" || args[1] == "--text" {
                        cfg.mode = Mode::Text;
                        cfg.output_file = Some(args[2].to_string());
                    } else if args[1] == "-f" || args[1] == "--file" {
                        cfg.mode = Mode::File(args[2].to_string());
                    } else {
                        return Err(InputError::InvalidParameters);
                    }
                } else {
                    return Err(InputError::InvalidParameters);
                }
            }
            4 => {
                if args[2].ends_with(".txt") && args[3].ends_with(".txt") {
                    if args[1] == "-f" || args[1] == "--file" {
                        cfg.mode = Mode::File(args[2].to_string());
                        cfg.output_file = Some(args[3].to_string());
                    } else {
                        return Err(InputError::InvalidParameters);
                    }
                } else {
                    return Err(InputError::IncorrectFileExtension);
                }
            }
            _ => {
                return Err(InputError::InvalidParameters);
            }
        };

        Ok(cfg)
    }
}
