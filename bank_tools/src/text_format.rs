/// Модуль выполняет обработку TXT файла
/// 
use std::io::{BufRead, BufReader, Read, Write};
use crate::model::{Transaction, Operation};
use crate::error::ToolsError;
use crate::common::parse_text_line;

/// Запись списка транзакций из TXT файла
pub fn read_text<R: Read>(source: R) -> Result<Vec<Transaction>, ToolsError> {

    //let file = File::open(file_name)?;
    let reader = BufReader::new(source);
    let mut transactions: Vec<Transaction> = Vec::new();

    for line  in reader.lines() {
        
        let line = line?;
        let parts: Vec<&str> = line.trim().split(';').collect();
        if parts.len() != 4 {
            return Err(ToolsError::FileFormatError("Не корректный TXT формат".into()));
        }
        
        transactions.push(parse_text_line(parts)?);

    }
    Ok(transactions)
} 

/// Запись списка транзакций в TXT файл
pub fn write_to_text<W: Write>(dest: &mut W , trs: &Vec<Transaction>) -> Result<(), ToolsError> {

    let mut buffer = String::new();
    for (index, tr) in trs.iter().enumerate() {

        buffer.push_str(&format!("{};{};{};{}",
                tr.date.to_string(), tr.category, 
                if tr.operation == Operation::Expense {"expense"} else {"income"}, 
                tr.amount.0.to_string()));
        if index < trs.len() - 1 {
            buffer.push_str("\n");
        }        
    } 
    dest.write_all(buffer.as_bytes())?;

    Ok(())
}