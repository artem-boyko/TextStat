use super::errors::InputError;
use crate::modules::report::Report;
use std::{
    fs::File,
    io::{ErrorKind, Write},
};

pub(super) fn save_report(report: &Report, path: &str) -> Result<(), InputError> {
    let mut file = File::create_new(path).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => InputError::AlreadyExistingFile,
        _ => e.into(),
    })?;

    write!(file, "{report}")?;

    Ok(())
}
