use std::io::{BufRead, BufReader, BufWriter}
use std::net::{TcpListener, TcpStream, UdpSocket, SocketAddr};
use quotes_stream::StreamError;
use std::thread;


fn handle_client(stream: TcpStream) -> Result<(), StreamError> {
    let target_addr = stream.local_addr();
    let mut reader = BufReader::new(stream);
    let mut writer = BufWriter::new(stream);
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!("")
            }
            Ok(_) => {}
            Err(e) => {
                println!("")
            }
        }
    }
    
    
    Ok(())
}

fn main() -> Result<(), StreamError>{
    let listener = TcpListener::bind("127.0.0.1:7878")?;

    for stream in listener.incoming() {
        let stream = stream?;
               
                
    }
    Ok(())
}