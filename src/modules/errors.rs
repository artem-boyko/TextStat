use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum InputError {
    #[error("File not found. Please check the file path or verify that the file exists")]
    FileNotFound,

    #[error("The file must have the extension .txt")]
    IncorrectFileExtension,

    #[error("A file with this name already exists")]
    AlreadyExistingFile,

    #[error("Incorrect parameters provided. Please check the documentation")]
    InvalidParameters,

    #[error("Error occurred: {0}")]
    IoError(#[from] std::io::Error),
}
