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
pub fn compare<R: Read>(source1: R, format_source1: Format,
               source2: R, format_source2: Format) -> Result<(), ToolsError> {


    let left = match format_source1 {
        Format::Csv => read_csv(source1)?,
        Format::Text => read_text(source1)?,
        Format::Bin => read_bin(source1)?,
    };

    let right = match format_source2 {
        Format::Csv => read_csv(source2)?,
        Format::Text => read_text(source2)?,
        Format::Bin => read_bin(source2)?,
    };            

    if left.len() != right.len() {
        return Err(ToolsError::TransactionsNotEqual(
            format!("Разное количество транзакций: {} и {}", left.len(), right.len())
        )); 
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
            return Err(ToolsError::TransactionsNotEqual(result));
        }
    }

    Ok(())

}


#[cfg(test)]
mod tests {
    
    use crate::model::{Date, Transaction, Sum, Operation, Format};
    use crate::{compare, convert};
    use crate::csv_format::read_csv;
    use crate::text_format::read_text;
    use crate::bin_format::read_bin;
    

    use std::fs::{self, File};
    use std::io::{BufRead, BufReader, Write, Cursor};

    // тест на успешный парсинг csv;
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

    // тест на успешный парсинг text;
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

    // тест на успешный парсинг bin;
    #[test]
    fn test_bin_parsing() {
        
        let file_path = "test_parse_bin.bin";
        
        let data: [u8; 57] = [0xBF, 0x19, 0x1A, 0x00, 0x01, 0x04, 0xEA, 0x07, 0x06, 0x73, 0x61, 0x6C, 0x61, 0x72, 0x79, 0x06,
                              0x69, 0x6E, 0x63, 0x6F, 0x6D, 0x65, 0xC0, 0xD4, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x19, 0x00,
                              0x02, 0x04, 0xEA, 0x07, 0x04, 0x72, 0x65, 0x6E, 0x74, 0x07, 0x65, 0x78, 0x70, 0x65, 0x6E, 0x73,
                              0x65, 0x40, 0x9C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        
        let tmp: Vec<Transaction> = vec![
            Transaction { date: Date {day: 1, month: 4, year: 2026}, 
                        category: "salary".to_string(), 
                        operation: Operation::Incom, amount: Sum(120000) },
            Transaction { date: Date {day: 2, month: 4, year: 2026}, 
                        category: "rent".to_string(), 
                        operation: Operation::Expense, amount: Sum(40000) },
        ];

        let mut f = File::create(file_path).unwrap();
        f.write_all(&data).unwrap();

        let f = File::open(file_path).unwrap();
        let loaded = read_bin(f).unwrap();
        assert_eq!(tmp[0], loaded[0]);
        assert_eq!(tmp[1], loaded[1]);

        fs::remove_file(file_path).unwrap();
    }

    // тест на одну ошибку CSV формата;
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

    // тест на одну ошибку CSV формата;
    #[test]
    fn test_txt_parsing_error_format() {
        let file_path = "test_parse_txt_err.txt";

        // Создаём CSV-файл вручную
        let mut f = File::create(file_path).unwrap();
        writeln!(f, "2026-04-01;salary;income;120000").unwrap();
        writeln!(f, "2026-04-02,rent,expense,40000").unwrap();

        let f = File::open(file_path).unwrap();
        let result = read_text(f);
              
        assert!(result.is_err());

        fs::remove_file(file_path).unwrap();
    }

    // тест на конвертацию между форматами;
    #[test]
    fn test_convert_csv_to_txt() {
        let file_csv = "test_convet_csv.csv";
        let file_txt = "test_convet_txt.txt";

        // Создаём CSV-файл вручную
        let mut f = File::create(file_csv).unwrap();
        writeln!(f, "date,category,kind,amount").unwrap();
        writeln!(f, "2026-04-01,salary,income,120000").unwrap();
        writeln!(f, "2026-04-02,rent,expense,40000").unwrap();


        let fcsv = File::open(file_csv).unwrap();
        let mut ftxt = File::create(file_txt).unwrap();

        convert(fcsv, Format::Csv, &mut ftxt, Format::Text).unwrap();

        
        let fconvert = File::open(file_txt).unwrap();
        let reader = BufReader::new(fconvert);
        let mut lines = reader.lines();
        let line1 = lines.next().unwrap().unwrap();
        let line2 = lines.next().unwrap().unwrap();
        
        assert_eq!(line1, "2026-04-01;salary;income;120000");
        assert_eq!(line2, "2026-04-02;rent;expense;40000");

        fs::remove_file(file_csv).unwrap();
        fs::remove_file(file_txt).unwrap();
    }

    
    // тест на comparer для совпадающих данных;
    #[test]
    fn test_compare_ok() {

        let file_csv = "test_compare_ok_csv.csv";
        let file_txt = "test_compare_ok_txt.txt";

        let mut fcsv = File::create(file_csv).unwrap();
        writeln!(fcsv, "date,category,kind,amount").unwrap();
        writeln!(fcsv, "2026-04-01,salary,income,120000").unwrap();
        writeln!(fcsv, "2026-04-02,rent,expense,40000").unwrap();

        let mut ftxt = File::create(file_txt).unwrap();
        writeln!(ftxt, "2026-04-01;salary;income;120000").unwrap();
        writeln!(ftxt, "2026-04-02;rent;expense;40000").unwrap();


        let fcsv = File::open(file_csv).unwrap();
        let ftxt = File::open(file_txt).unwrap();
        
        let result = compare(fcsv, Format::Csv, ftxt, Format::Text);
        
        assert!(result.is_ok());

        fs::remove_file(file_csv).unwrap();
        fs::remove_file(file_txt).unwrap();
    }

    // тест на comparer для различающихся данных;
    #[test]
    fn test_compare_error() {

        let file_csv = "test_compare_err_csv.csv";
        let file_txt = "test_compare_err_txt.txt";

        let mut fcsv = File::create(file_csv).unwrap();
        writeln!(fcsv, "date,category,kind,amount").unwrap();
        writeln!(fcsv, "2026-04-01,salary,income,120000").unwrap();
        writeln!(fcsv, "2026-04-02,rent,expense,40000").unwrap();

        let mut ftxt = File::create(file_txt).unwrap();
        writeln!(ftxt, "2026-04-02;salary;income;1200").unwrap();
        writeln!(ftxt, "2026-04-02;rent;expense;4000").unwrap();


        let fcsv = File::open(file_csv).unwrap();
        let ftxt = File::open(file_txt).unwrap();
        
        let result = compare(fcsv, Format::Csv, ftxt, Format::Text);
        
        assert!(result.is_err());

        fs::remove_file(file_csv).unwrap();
        fs::remove_file(file_txt).unwrap();
    }

    // хотя бы один тест через Cursor, чтобы проверить работу через абстрактный ввод.
    #[test]
    fn test_csv_parsing_from_cursor() {
        let data = b"date,category,kind,amount\n2026-04-01,salary,income,120000\n2026-04-02,rent,expense,40000\n";
        let cursor = Cursor::new(&data[..]);

        let tmp: Vec<Transaction> = vec![
            Transaction { date: Date {day: 1, month: 4, year: 2026}, 
                        category: "salary".to_string(), 
                        operation: Operation::Incom, amount: Sum(120000) },
            Transaction { date: Date {day: 2, month: 4, year: 2026}, 
                        category: "rent".to_string(), 
                        operation: Operation::Expense, amount: Sum(40000) },
        ];
        
        let loaded = read_csv(cursor).unwrap();
        assert_eq!(tmp[0], loaded[0]);
        assert_eq!(tmp[1], loaded[1]);

    }

}



