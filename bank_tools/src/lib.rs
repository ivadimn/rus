/// Основной модуль библиотеки

use std::{io::Write, io::Read};

pub mod model;
mod csv_format;
mod text_format;
mod bin_format;
pub mod error;
mod common;

use crate::{error::ToolsError, model::Format, model::Operation};
use crate::csv_format::{read_csv, write_to_csv};
use crate::text_format::{read_text, write_to_text};
use crate::bin_format::{read_bin, write_to_bin};


/// Конвертирует данные из одного формата в другой
pub fn convert<R: Read, W: Write>(source: R, format_source: Format,
               dest: &mut W, format_dest: Format) -> Result<(), ToolsError> {


    let data = match format_source {
        Format::Csv => read_csv(source)?,
        Format::Text => read_text(source)?,
        Format::Bin => read_bin(source)?,
    };            

    match format_dest {
        Format::Csv => write_to_csv(dest, &data)?,
        Format::Text => write_to_text(dest, &data)?,
        Format::Bin =>  write_to_bin(dest, &data)?,
          
    }

    Ok(())
}

/// Конвертирует данные из одного формата в другой
pub fn compare<R: Read>(source1: R, format_source: Format,
               source2: R, format_dest: Format) -> Result<String, ToolsError> {


    let left = match format_source {
        Format::Csv => read_csv(source1)?,
        Format::Text => read_text(source1)?,
        Format::Bin => read_bin(source1)?,
    };

    let right = match format_dest {
        Format::Csv => read_csv(source2)?,
        Format::Text => read_text(source2)?,
        Format::Bin => read_bin(source2)?,
    };            

    if left.len() != right.len() {
        return Ok(format!("Разное количество транзакций: {} и {}", left.len(), right.len()));
    }


    for (index, tr1) in left.into_iter().enumerate() {
        let tr2 = &right[index];
        if tr1 == *tr2 {
            continue;
        }
        else {
            let mut result = String::from(
                format!("Транзакции отличаются на позиции {}:\n", index + 1)); 
            if tr1.date != tr2.date {
                result.push_str(&format!("\tДата: {} !=  {}\n", 
                                                tr1.date.to_string(), tr2.date.to_string()));
            }    
            if tr1.category != tr2.category {
                result.push_str(&format!("\tКатегория: {} !=  {}\n", 
                                                tr1.category, tr2.category));
            }
            if tr1.operation != tr2.operation {
                let op1 = match tr1.operation {
                    Operation::Expense => "expense",
                    Operation::Incom => "income",
                };
                let op2 = match tr1.operation {
                    Operation::Expense => "expense",
                    Operation::Incom => "income",
                };
                result.push_str(&format!("\tКатегория: {} !=  {}\n", op1, op2));
            }

            if tr1.amount != tr2.amount {
                result.push_str(&format!("\tСумма: {} !=  {}\n", 
                                                tr1.amount.0, tr2.amount.0));
            }
            return Ok(result);
        }
    }

    Ok("Транзакции равны".into())

}

// тест на успешный парсинг csv;
// тест на успешный парсинг text;
// тест на успешный парсинг bin;
// тест хотя бы на одну ошибку для каждого формата;
// тест на конвертацию между форматами;
// тест на comparer для совпадающих данных;
// тест на comparer для различающихся данных;
// хотя бы один тест через Cursor, чтобы проверить работу через абстрактный ввод.

#[cfg(test)]
mod tests {
    
    use crate::model::{Date, Transaction, Sum, Operation};
    use crate::csv_format::read_csv;
    use crate::text_format::read_text;
    use crate::bin_format::{read_bin, write_to_bin};
    

    use std::fs::{self, File};
    use std::io::Write;

    #[test]
    fn test_csv_parsing() {
         let file_path = "test_parse_csv.csv";

        // Создаём CSV-файл вручную
        let mut f = File::create(file_path).unwrap();
        writeln!(f, "date,category,kind,amount").unwrap();
        writeln!(f, "2026-04-01,salary,income,120000").unwrap();
        writeln!(f, "2026-04-02,rent,expense,40000").unwrap();

        let tmp: Vec<Transaction> = vec![
            Transaction { date: Date {day: 1, month: 4, year: 2026}, 
                        category: "salary".to_string(), 
                        operation: Operation::Incom, amount: Sum(120000) },
            Transaction { date: Date {day: 2, month: 4, year: 2026}, 
                        category: "rent".to_string(), 
                        operation: Operation::Expense, amount: Sum(40000) },
        ];

        let f = File::open(file_path).unwrap();
        let loaded = read_csv(f).unwrap();
        assert_eq!(tmp[0], loaded[0]);
        assert_eq!(tmp[1], loaded[1]);

        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_txt_parsing() {
         let file_path = "test_parse_txt.txt";

        // Создаём TXT-файл вручную
        let mut f = File::create(file_path).unwrap();
        writeln!(f, "2026-04-01;salary;income;120000").unwrap();
        writeln!(f, "2026-04-02;rent;expense;40000").unwrap();

        let tmp: Vec<Transaction> = vec![
            Transaction { date: Date {day: 1, month: 4, year: 2026}, 
                        category: "salary".to_string(), 
                        operation: Operation::Incom, amount: Sum(120000) },
            Transaction { date: Date {day: 2, month: 4, year: 2026}, 
                        category: "rent".to_string(), 
                        operation: Operation::Expense, amount: Sum(40000) },
        ];

        let f = File::open(file_path).unwrap();
        let loaded = read_text(f).unwrap();

        println!("{:?}", loaded);

        assert_eq!(tmp[0], loaded[0]);
        assert_eq!(tmp[1], loaded[1]);

        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_bin_parsing() {
        let file_path = "test_parse_bin.bin";

        let tmp: Vec<Transaction> = vec![
            Transaction { date: Date {day: 1, month: 4, year: 2026}, 
                        category: "salary".to_string(), 
                        operation: Operation::Incom, amount: Sum(120000) },
            Transaction { date: Date {day: 2, month: 4, year: 2026}, 
                        category: "rent".to_string(), 
                        operation: Operation::Expense, amount: Sum(40000) },
        ];

        let mut f = File::create(file_path).unwrap();
        write_to_bin(&mut f, &tmp).unwrap();

        let f = File::open(file_path).unwrap();
        let loaded = read_bin(f).unwrap();
        assert_eq!(tmp[0], loaded[0]);
        assert_eq!(tmp[1], loaded[1]);

        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_csv_parsing_error_format() {
         let file_path = "test_parse_csv_err.csv";

        // Создаём CSV-файл вручную
        let mut f = File::create(file_path).unwrap();
        writeln!(f, "date,category,kind,amount").unwrap();
        writeln!(f, "2026-04-01salary,income,120000").unwrap();
        writeln!(f, "2026-04-02,rent,expense,40000").unwrap();

        let f = File::open(file_path).unwrap();
        let result = read_csv(f);
              
        assert!(result.is_err());

        fs::remove_file(file_path).unwrap();
    }

}



