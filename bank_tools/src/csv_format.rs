/// Модуль выполняет обработку CSV файла

use std::io::{BufRead, BufReader, Read, Write};
use crate::model::{Operation, Transaction};
use crate::error::{ToolsError};
use crate::common::parse_text_line;

/// Запись списка транзакций из CSV файла
pub fn read_csv(source: impl Read) -> Result<Vec<Transaction>, ToolsError> {

    //let file = File::open(file_name)?;
    let reader = BufReader::new(source);
    let mut transactions: Vec<Transaction> = Vec::new();

    for (index, line)  in reader.lines().enumerate() {
        if index == 0 {
            continue;
        }
        let line = line?;
        let parts: Vec<&str> = line.trim().split(',').collect();
        if parts.len() != 4 {
            return Err(ToolsError::FileFormatError("Не корректный CSV формат".into()));
        }
        
        transactions.push(parse_text_line(parts)?);

    }
    Ok(transactions)
} 

/// Запись списка транзакций в CSV файл
pub fn write_to_csv(dest: &mut impl Write , trs: &Vec<Transaction>) -> Result<(), ToolsError> {

    let mut buffer = String::new();
    buffer.push_str("date,category,kind,amount");
    for tr in trs {
        buffer.push_str(&format!("\n{},{},{},{}",
                tr.date.to_string(), tr.category, 
                if tr.operation == Operation::Expense {"expense"} else {"income"}, 
                tr.amount.0.to_string()));
    } 
    dest.write_all(buffer.as_bytes())?;

    Ok(())
}

