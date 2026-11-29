/// модуль converter
use std::fs::File;
use std::io::{self, Read, Write};
use std::env;

use bank_tools::error::ToolsError;
use bank_tools::{convert, model::Format};

fn main() -> Result<(), ToolsError>{
  
    let args: Vec<String> = env::args().collect();

    if args.len() < 5 {
        eprintln!("Преобразование списка транзакций из одного формата в другой.");
        eprintln!("Использование:");
        eprintln!("  cargo run --bin converter -- <source> <source_format> <destination> <destination_format>");
        eprintln!("  cargo run --bin converter -- stdin <source_format> <destination> <destination_format>");
        eprintln!("  cargo run --bin converter -- <source> <source_format> stdout <destination_format>");
        eprintln!("Примеры:");
        eprintln!("  cargo run --bin converter -- file.csv CSV file.txt TXT");
        eprintln!("При использовании для ввод или вывода Терминала:");
        eprintln!("  cargo run --bin converter -- stdin CSV file.txt TXT");
        eprintln!("  cargo run --bin converter -- file.csv CSV stdout TXT");
        
        return Ok(());
    }

    let source_format = match args[2].to_lowercase().as_str() {
        "csv" => Format::Csv,
        "txt" => Format::Text,
        "bin" => Format::Bin,
        other => return Err(ToolsError::FileFormatError(
            format!("Введён некорректный формат: {}", other))),
    };

    let dest_format = match args[4].to_lowercase().as_str() {
        "csv" => Format::Csv,
        "txt" => Format::Text,
        "bin" => Format::Bin,
        other => return Err(ToolsError::FileFormatError(
            format!("Введён некорректный формат: {}", other))),
    };

    let source: Box<dyn Read> = match args[1].as_str() {
        "stdin" => Box::new(io::stdin()),
        other => Box::new(File::open(other)?),
    };

    let mut dest: Box<dyn Write> = match args[3].as_str() {
        "stdout" => Box::new(io::stdout()),
        other => Box::new(File::create(other)?),
    };
        
    if args[1].as_str() == "stdin" && source_format == Format::Bin {
        return Err(ToolsError::InvalidMode("При формате BIN нельзя вволить с терминала.".into()));    
    }

    if args[1].as_str() == "stdin" {
        println!("Введите данные (Ctrl-D - для завершния ввода):");
    }

    convert(source, source_format, &mut dest, dest_format)?;

    if args[3].as_str() == "stdout" {
        println!("\n");
    }

    Ok(())

}


