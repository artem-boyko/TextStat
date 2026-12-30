use super::errors::InputError;
use crate::modules::report::Report;
use std::{
    fs::File,
    io::{ErrorKind, Write},
};

pub(super) fn save_report(report: &Report, path: &str) -> Result<(), InputError> {
    let mut file = File::create_new(path).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => InputError::AlreadyExistingFile,
        _ => InputError::SomeError(e.to_string()),
    })?;

    write!(file, "{report}").map_err(|e| InputError::SomeError(e.to_string()))?;

    Ok(())
}
