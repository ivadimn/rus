use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub enum StreamError {
    IOError(std::io::Error),
    ParseError(String),
}

impl Display for StreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IOError(err) => write!(f, "Ошибка ввода/вывода {}", err),
            Self::ParseError(err) => write!(f, "Ошибка преобразования {}", err),
        }
    }
}

impl Error for StreamError { }

impl From<std::io::Error> for StreamError {
    fn from(value: std::io::Error) -> Self {
        Self::IOError(value)
    }
}