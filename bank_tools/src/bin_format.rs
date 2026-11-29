/// Модуль выполняет обработку двоичного файла

use std::io::{BufReader, Read, Write};
use crate::model::{Transaction};
use crate::error::{ToolsError};

const BIN_SIGNATURE: u16 = 0x19BF;
const SIZE_SIGNATURE: usize = 2;
const SIZE_ITEM_SIZE: usize = 2;


/// Чтение списка транзакций из двоичного файла
pub fn read_bin<R: Read>(source: R) -> Result<Vec<Transaction>, ToolsError> {

    let mut pos = 0usize;
    let mut buffer: Vec<u8> = Vec::new();
    let mut reader = BufReader::new(source);
    reader.read_to_end(&mut buffer)?;
    
    let Some(buf) = buffer[pos .. pos + SIZE_SIGNATURE].as_array() else {
        return Err(ToolsError::FileFormatError("Не корректный BIN формат".into()));
    };

    if u16::from_ne_bytes(*buf) != BIN_SIGNATURE {
        return Err(ToolsError::FileFormatError("Не корректный BIN формат".into()));
    }
    
    pos += SIZE_SIGNATURE;

    let mut transactions: Vec<Transaction> = Vec::new();

    while pos < buffer.len() {
        let Some(buf) = buffer[pos .. pos + SIZE_ITEM_SIZE].as_array() else {
            return Err(ToolsError::FileFormatError("Не корректный BIN формат".into()));
        };
        let item_size = u16::from_ne_bytes(*buf);
        pos += SIZE_ITEM_SIZE;

        let mut item_buf: Vec<u8> = Vec::new();
        item_buf.extend(buffer[pos .. pos + item_size as usize].iter());
        
        
        let item = Transaction::from_bytes(&item_buf)?;

        pos += item_size as usize;
        
        transactions.push(item);
    }

    Ok(transactions)
} 

/// Запись списка транзакций в двоичный файл
pub fn write_to_bin<W: Write>(dest: &mut W , trs: &Vec<Transaction>) -> Result<(), ToolsError> {

    let mut buffer: Vec<u8> = Vec::new();
    buffer.extend(BIN_SIGNATURE.to_ne_bytes());
    for tr in trs {
        let item: Vec<u8> = tr.into();
        buffer.extend(item);
                
    } 
    dest.write_all(&buffer)?;

    Ok(())
}
