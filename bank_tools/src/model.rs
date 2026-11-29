/// Модуль описывающий типы данных для обработки данных

use crate::error::{ToolsError, DataError};

const SIZE_DATE: usize = 4;
const SIZE_CATEGORY: usize = 1;
const SIZE_OPERATION: usize = 1;
const SIZE_AMOUNT: usize = 8;

/// Возможные форматы файлов для обработки
#[derive(Debug, PartialEq, Eq)]
pub enum Format {
    Csv,
    Text,
    Bin,
}

/// Возможные операции
#[derive(Debug, PartialEq, Eq)]
pub enum Operation {
    Incom,
    Expense,
}

/// Внутреннее представление даты
#[derive(Debug, PartialEq, Eq)]
pub struct Date {
    pub day: u8,
    pub month: u8,
    pub year: u16,
}

impl Date {
    pub fn to_string(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
    
}

#[derive(Debug, PartialEq, Eq)]
pub struct Sum(pub i64);

/// Внутреннее представление транзакции
#[derive(Debug, PartialEq, Eq)]
pub struct Transaction {
    pub date: Date,
    pub category: String,
    pub operation: Operation,
    pub amount: Sum,
}


/// Преобразование транзакции в вектор байтов для записив в двоичный файл.
impl From<&Transaction> for Vec<u8> {
    fn from(value:&Transaction) -> Self {
        let mut buffer: Vec<u8> = Vec::new();

        let mut item_size: u16 = (SIZE_DATE + SIZE_CATEGORY + SIZE_OPERATION + SIZE_AMOUNT) as u16;

        let mut date: u32 = (value.date.year as u32) << 16; 
        date += (value.date.month as u32) << 8;
        date += value.date.day as u32;

        let operation = match value.operation {
            Operation::Expense => ("expense".len() as u8, "expense"),
            Operation::Incom => ("income".len() as u8, "income"),
        };

        let category_size: u8 = value.category.len() as u8;
        item_size += category_size as u16 + operation.0 as u16;

        buffer.extend(item_size.to_ne_bytes());
        buffer.extend(date.to_ne_bytes());
        buffer.extend(category_size.to_ne_bytes());
        buffer.extend(value.category.as_bytes());
        buffer.extend(operation.0.to_ne_bytes());
        buffer.extend(operation.1.as_bytes());
        buffer.extend(value.amount.0.to_ne_bytes());
        buffer



    }
}

impl Transaction {
    /// Преобразование транзакции в вектор байтов для записив в двоичный файл.
    pub fn from_bytes(item: &[u8]) -> Result<Self, ToolsError> {
        let mut pos = 0usize;

        let Some(buf) = item[pos .. pos + SIZE_DATE].as_array() else {
            return Err(ToolsError::FileDataError(DataError::UnexpectedEndOfFile))
        };
        let date: u32 = u32::from_ne_bytes(*buf);
        
        pos += SIZE_DATE;

        let Some(buf) = item[pos .. pos + SIZE_CATEGORY].as_array() else {
            return Err(ToolsError::FileDataError(DataError::UnexpectedEndOfFile))
        };
        let category_size: u8 = u8::from_ne_bytes(*buf);
        pos += SIZE_CATEGORY;

        let mut name: Vec<u8> = Vec::new();
        name.extend(item[pos .. pos + category_size as usize].iter());  
        let Ok(category) = String::from_utf8(name) else {
            return Err(ToolsError::FileDataError(
                DataError::ParseValueError("Не удалось прочитать категорию".into())));
        };

        pos += category_size as usize;

        let Some(buf) = item[pos .. pos + SIZE_OPERATION].as_array() else {
            return Err(ToolsError::FileDataError(DataError::UnexpectedEndOfFile))
        };
        let operation_size: u8 = u8::from_ne_bytes(*buf);
        pos += SIZE_OPERATION;
        
        let mut name: Vec<u8> = Vec::new();
        name.extend(item[pos .. pos + operation_size as usize].iter());  
        let Ok(operation) = String::from_utf8(name) else {
            return Err(ToolsError::FileDataError(
                DataError::ParseValueError("Не удалось прочитать тип операции".into())));
        };

        pos += operation_size as usize;

        let Some(buf) = item[pos .. pos + SIZE_AMOUNT].as_array() else {
            return Err(ToolsError::FileDataError(DataError::UnexpectedEndOfFile))
        };
        let amount: i64 = i64::from_ne_bytes(*buf);


        let year: u16 = (date >> 16) as u16;
        let month: u8 = ((date & 0x0000FF00) >> 8) as u8;
        let day: u8 = (date & 0x000000FF) as u8;

        let category = category.into();
        let operation = if operation == "expense" {Operation::Expense}
                        else {Operation::Incom};
        
        Ok(Transaction { date: Date { day, month, year }, category, 
                operation, amount: Sum(amount) })   
        
    }
}