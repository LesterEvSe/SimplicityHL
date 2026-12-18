use std::path::PathBuf;
use std::{fmt, io};

pub enum CliError {
    ReadFile {
        path: PathBuf,
        source: io::Error,
    },
    #[cfg(feature = "serde")]
    ParseValues {
        path: PathBuf,
        source: serde_json::Error,
    },
    InvalidDependency(String),
    UnknownProjectRoot,
    EntryOutsideRoot {
        entry: PathBuf,
        root: PathBuf,
    },
    Dependencies(simplicityhl::error::Error),
    /// The library reports most failures as plain strings.
    Message(String),
}

/// `main` prints its error through `Debug`.
impl fmt::Debug for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadFile { path, source } => {
                write!(f, "Failed to read '{}': {source}", path.display())
            }
            #[cfg(feature = "serde")]
            Self::ParseValues { path, source } => {
                write!(f, "Failed to parse '{}': {source}", path.display())
            }
            Self::InvalidDependency(arg) => write!(
                f,
                "Library argument must be in format [CONTEXT:]ALIAS=PATH, got '{arg}'"
            ),
            Self::UnknownProjectRoot => {
                f.write_str("Failed to determine project root directory from entry file")
            }
            Self::EntryOutsideRoot { entry, root } => write!(
                f,
                "Entry file '{}' is outside project root '{}'",
                entry.display(),
                root.display()
            ),
            Self::Dependencies(error) => error.fmt(f),
            Self::Message(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for CliError {}

impl From<String> for CliError {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}
