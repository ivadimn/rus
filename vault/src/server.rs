use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use crate::vault::{Item, Vault, VaultError};
use rand::Rng;


pub fn handle_client(stream: TcpStream, vault: Arc<Mutex<Vault>>) {
    let mut writer = stream.try_clone().expect("Faild to clone stream");
    let mut reader = BufReader::new(stream);

    let _ = writer.write_all(b"Welcom to the Vault!\n");
    let _ =  writer.flush();

    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                //EOF клиент закрыл соединение
                return;
            }
            Ok(_) => {
                let input= line.trim();
                if input.is_empty() {
                    let _ = writer.flush();
                    continue;
                }
                if input.eq_ignore_ascii_case("EXIT") {
                    let _ = writer.write_all(b"BYE\n");
                    let _ = writer.flush();
                    return;
                }

                let response = {
                    let mut v = vault.lock().unwrap();
                    process_command(input, &mut v)
                };
                if response == "EXIT\n" {
                    let _ = writer.write_all(b"BYE\n");
                    let _ = writer.flush();
                    return;
                }
                let _ = writer.write_all(response.as_bytes());
                let _ = writer.flush();
            }
            Err(_) => return,
        }   
    }
        
}

pub fn process_command(input: &str, vault: &mut Vault) -> String {
    let mut parts = input.split_whitespace();
    match parts.next() {
        Some("PING") => {
            let mut rng = rand::rng();
            let delay_sec = rng.random_range(1..=5);
            std::thread::sleep(Duration::from_secs(delay_sec));
           "PONG\n".to_string() 
        },
        Some("PUT") => {
            let id = parts.next().and_then(|s| s.parse::<u32>().ok());
            let name = parts.next();
            let size = parts.next().and_then(|s| s.parse::<u32>().ok());
            if let (Some(id), Some(name), Some(size)) = (id, name, size) {
                let item = Item {
                    name: name.to_string(),
                    size,
                };
                match vault.put(id, item, 100) {
                    Ok(_) => "Ok: item stored\n".to_string(),
                    Err(VaultError::VaultFull) => "ERROR: vault full\n".to_string(),
                    Err(VaultError::CellFull) => "ERROR: cell full\n".to_string(),
                    _ => "ERROR: unknown".to_string(),
                }  
            } else {
                "ERROR: usage PUT <id> <name> <size>\n".to_string()
            }
            
        }
        Some("GET") => {
            if let Some(id_str) = parts.next() {
                if let Ok(id) = id_str.parse::<u32>() {
                    match vault.get(id)  {
                        Ok(Some(items)) => items,
                        Ok(None) => "Cell is empty\n".to_string(),
                        Err(VaultError::CellNotFound) => "ERROR: cell not found\n".to_string(),
                        _ => "ERROR: unknown\n".to_string(),
                    }
                } else {
                    "ERROR: invalid id\n".to_string()
                }
            } else {
                "ERROR: usage GET <id>\n".to_string()
            }
        }
        Some("TAKE") => {
            let id = parts.next().and_then(|s| s.parse::<u32>().ok());
            let name = parts.next();
            if let (Some(id), Some(name)) = (id, name) {
                match vault.take(id, name) {
                    Ok(item) => format!("Из ячейки {} изъято {}, {}\n", id, item.name, item.size),
                    Err(VaultError::CellNotFound) => "ERROR: cell not found\n".to_string(),
                    Err(VaultError::ItemNotFound) => "ERROR: item not found\n".to_string(),
                    _ => "ERROR: unknown\n".to_string(),
                }
            } else {
                "ERROR: usage TAKE <id> <name>\n".to_string()
            }
        },
        Some("LIST") => {
            format!("{}\n", vault.list().unwrap_or_else(|| "Vault is empty".to_string()))
        },
        Some("EXIT") => "EXIT\n".to_string(),
        _ => "ERROR: unknown command\n".to_string(),
    }
}