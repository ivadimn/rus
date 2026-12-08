use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

mod vault;
mod server;

use crate::server::handle_client;
use crate::vault::Vault;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on port 7878");

    let vault = Arc::new(Mutex::new(Vault::new(10)));

    for stream in listener.incoming() { //получаем каждое новое подключение
        match stream {
            Ok(stream) => {
                let vault = Arc::clone(&vault);
                thread::spawn(move || {
                    handle_client(stream, vault);
                });
            },
            Err(e) => eprintln!("Connection failed: {}", e),
        }
    }

    Ok(())
}
