use std::{fmt, io};

#[derive(Debug)]
pub enum AppErr {
    NoProjDir,
    Io(io::Error),
    Db(String),
}

impl fmt::Display for AppErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProjDir => write!(f, "Could not determine application data directory"),
            Self::Io(err) => write!(f, "Filesystem error: {}", err),
            Self::Db(err) => write!(f, "Database error: {}", err),
        }
    }
}

impl std::error::Error for AppErr {}

impl From<io::Error> for AppErr {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
