/// Модуль описывающий типы ошибок возникающих при обработке данных

use std::{io};

#[derive(Debug)]
pub enum DataError {
    ParseValueError(String),
    InvalidOperation(String),
    UnexpectedEndOfFile
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataError::ParseValueError(error) => 
                write!(f, "Ошибка при обработке данных: {}", error),
            DataError::InvalidOperation(error) => 
                write!(f, "Не правильная операция: {}", error),
            DataError::UnexpectedEndOfFile => write!(f, "Неожиданный конец файла."),
        }
    }
}

#[derive(Debug)]
pub enum ToolsError {
    FileOpError(io::Error),
    FileFormatError(String),
    FileDataError(DataError),
    InvalidMode(String),
    TransactionsNotEqual(String),
}

impl std::fmt::Display for ToolsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolsError::FileFormatError(fname) => write!(f, "Ошибка формата файла: {}", fname),
            ToolsError::FileOpError(err) => write!(f, "Ошибка: {}", err),
            ToolsError::FileDataError(data_error) => 
                    write!(f, "Ошибка при обработке файла: {}", data_error),
            ToolsError::InvalidMode(error) => 
                    write!(f, "Некорректный режим: {}", error),
            ToolsError::TransactionsNotEqual(error) => write!(f, "{}", error),
        }
    }
}

impl From<DataError> for ToolsError {
    fn from(value: DataError) -> Self {
        Self::FileDataError(value)
    }
}

impl std::error::Error for DataError {
    
}

impl std::error::Error for ToolsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
       match self {
           Self::FileOpError(_) => None,
           Self::FileFormatError(_) => None,
           Self::InvalidMode(_) => None,
           Self::TransactionsNotEqual(_) => None,
           Self::FileDataError(data_error ) => Some(data_error),
       } 
    }
}

impl From<io::Error> for ToolsError {
    fn from(value: io::Error) -> Self {
        Self::FileOpError(value)
    }
}


