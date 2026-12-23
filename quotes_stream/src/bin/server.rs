use std::io::{BufRead, BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream, UdpSocket, SocketAddr};
use quotes_stream::StreamError;
use std::thread;


fn handle_client(stream: TcpStream) -> Result<(), StreamError> {
    let target_addr = stream.local_addr();
    let mut writer = BufWriter::new(stream.try_clone()?);
    let mut reader = BufReader::new(stream);
    let mut line = String::new();

    let _ = writer.write_all(format!("Начали обработку клиента..\n").as_bytes());
    let _ =  writer.flush();
    
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!("Соединение закрыть клиентом!");
                break;
            },
            Ok(_) => {
                let input = line.trim();
                println!("Пришла команда {} от {:?}", input, target_addr);
                let _ = writer.write_all(format!("Обработали команду: {}\n", line).as_bytes());
                let _ =  writer.flush();
                send_quotes("127.0.0.1:7878".parse().unwrap())
            }
            Err(e) => {
                println!("Произошла какая-то ошибка {}", e);
                let _ = writer.write_all(format!("Произошла ошибка: {}, соединение закрытою\n",e).as_bytes());
                let _ =  writer.flush();
                return Err(StreamError::IOError(e));
            }
        }
    }
  
    Ok(())
}

fn send_quotes(target_addr: SocketAddr) -> Result<(), StreamError> {
    let socket = UdpSocket::bind("127.0.0.1:7878")?;
    socket.send_to("Отправлено по UDP\n".as_bytes(), target_addr)?;
    Ok(())
}

fn main() -> Result<(), StreamError>{
    let listener = TcpListener::bind("127.0.0.1:7878")?;

    for stream in listener.incoming() {
        let stream = stream?;
        thread::spawn(move || {
           handle_client(stream) 
        });               
    }
    Ok(())
}