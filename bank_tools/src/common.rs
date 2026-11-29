/// модуль обработки и конвертации текстовых строк в Транзакции

use crate::error::{ ToolsError, DataError};
use crate::model::{Date, Sum, Operation, Transaction};

/// Преобразование вектора текстовых строк в Транзакцию
pub fn parse_text_line(parts: Vec<&str>) -> Result<Transaction, ToolsError> {

    let date_parts:Vec<&str> = parts[0].split('-').collect();
    let date = parse_date(date_parts)?;
        
    let category = parts[1];
    let operation = parse_oper(parts[2])?;
    let amount = parse_sum(parts[3])?; 

    Ok(Transaction {date, category: category.to_string(), operation, amount })
}

/// Получение даты из строки 
pub fn parse_date(date: Vec<&str>) -> Result<Date, ToolsError> {

    let year = match date[0].parse::<u16>() {
        Ok(year) => year,
        Err(err) => 
                return Err(ToolsError::FileDataError(DataError::ParseValueError(
                    format!("Неправильная год: {}", err)))),
    };

    let month = match date[1].parse::<u8>() {
        Ok(month) => month,
        Err(err) => 
                return Err(ToolsError::FileDataError(DataError::ParseValueError(
                    format!("Неправильная месяц: {}", err)))),
    };

    let day = match date[2].parse::<u8>() {
        Ok(month) => month,
        Err(err) => 
                return Err(ToolsError::FileDataError(DataError::ParseValueError(
                    format!("Неправильный день: {}", err)))),
    };

    Ok(Date {day, month, year })

}

/// Полувение суммы из текстовой строки
pub fn parse_sum(sum: &str) -> Result<Sum, ToolsError> {
    match sum.parse::<i64>() {
        Ok(sum) => Ok(Sum(sum)),
        Err(err) => 
                return Err(ToolsError::FileDataError(DataError::ParseValueError(
                    format!("Неправильная сумма: {}", err)))),
    }
}

/// Полувение операции из текстовой строки
pub fn parse_oper(oper: &str) -> Result<Operation, ToolsError> {
    match oper {
        "income" => Ok(Operation::Incom),
        "expense" => Ok(Operation::Expense),
        other => 
                return Err(ToolsError::FileDataError(DataError::InvalidOperation(
                    format!("Неправильная операция: {}", other)))),
        }
}
