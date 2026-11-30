
use std::env;
use std::fs::File;
use bank_tools::error::{ToolsError};
use bank_tools::model::Format;
use bank_tools::compare;

fn main() -> Result<(), ToolsError> {
     let args: Vec<String> = env::args().collect();


    if args.len() < 5 {
        eprintln!("Сравнение двух списков транзакций из файлов.");
        eprintln!("Использование:");
        eprintln!("  cargo run --bin comparer -- <list1> <source_format> <list2> <destination_format>");
        eprintln!("Примеры:");
        eprintln!("  cargo run --bin comparer -- file.csv CSV file.txt TXT");

        return Ok(());
    }

    let source_format = match args[2].as_str() {
        "csv" => Format::Csv,
        "txt" => Format::Text,
        "bin" => Format::Bin,
        other => return Err(ToolsError::FileFormatError(
            format!("Введён некорректный формат: {}", other))),
    };

    let dest_format = match args[4].as_str() {
        "csv" => Format::Csv,
        "txt" => Format::Text,
        "bin" => Format::Bin,
        other => return Err(ToolsError::FileFormatError(
            format!("Введён некорректный формат: {}", other))),
    };

    let list1 = File::open(args[1].as_str())?;
    let list2 = File::open(args[3].as_str())?;

    let result = compare(list1, source_format, 
                                 list2, dest_format);
    match result {
        Ok(_) => println!("Транзакции равны!"),
        Err(err) => println!("{}", err),
    }    

    Ok(())
}