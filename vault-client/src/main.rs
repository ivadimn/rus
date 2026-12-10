use socket2::{Domain, Protocol, Socket, Type};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpStream, SocketAddr};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

enum ConnectionResult {
    Exit,
    Lost,
}
 
fn main() {
    
    
    loop {
        match connect() {
            Ok((stream, reader)) => {
                println!("Connected to server!");
                match handle_connection(stream) {
                    ConnectionResult::Exit => break,
                    ConnectionResult::Lost => {
                        println!("Connection lost. Recconecting in 2s...");
                        thread::sleep(Duration::from_secs(2));
                    }
                }
            },
            Err(err) => {
                eprintln!("Connect failed: {}. Retrying in 2s...", err);
                thread::sleep(Duration::from_secs(2));
            },
        }
    }
}

//Подключение к серверу
fn connect() -> io::Result<(TcpStream, BufReader<TcpStream>)> {
    let socket = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))?;
  
    // Включаем TCP keepalive
    socket.set_keepalive(true)?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        socket.set_tcp_keepalive(
           &socket2::TcpKeepalive::new()
               .with_time(Duration::from_secs(10))
               .with_interval(Duration::from_secs(5)),
        )?;
    }
    let addr: SocketAddr = "127.0.0.1:7878".parse().unwrap();
    socket.connect(&addr.into())?;
    
    let stream: TcpStream = socket.into();
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut reader = BufReader::new(stream.try_clone()?);

    let mut line = String::new();
    let _ = reader.read_line(&mut line);
    print!("{}", line);

    println!("Connected to server!");
    Ok((stream, reader))    
}

fn reconnect() -> (TcpStream, BufReader<TcpStream>) {
    loop {
        match connect() {
            Ok(pair) => return pair,
            Err(e) => {
                eprintln!("Reconnect failed: {}. Retrying in 2s...", e);
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
}

fn handle_connection(stream: TcpStream) -> ConnectionResult {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let stdin = io::stdin();

    //читаем приветствие
    let mut line = String::new();
    if reader.read_line(&mut line).is_ok() {
        print!("{}", line);
    }

    loop {
        print!("vault> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            return ConnectionResult::Lost;
        }

        let trimed = input.trim();
        if trimed.is_empty() {
            continue;
        }

        if trimed.eq_ignore_ascii_case("EXIT") {
            println!("Bye!");
            return ConnectionResult::Exit;
        }

        // PING - измеряем задержку
        if trimed.eq_ignore_ascii_case("PING") {
            match send_ping(&stream, &mut reader) {
                Ok(latency) => println!("PONG (latency: {}ms)", latency),
                Err(e) => {
                    println!("ERROR: server unreachable ({})", e);
                    return ConnectionResult::Lost;
                },
            }
            continue;
        }

        match send_command(&stream, &mut reader, trimed) {
            Ok(response) => print!("{}", response),
            Err(e) => {
                println!("ERROR: connection lost ({})", e);
                return ConnectionResult::Lost;
            },
        }
    }
}

fn send_ping(mut stream: &TcpStream, reader: &mut BufReader<TcpStream>) -> io::Result<u64> {
    let start = Instant::now();
    stream.write_all(b"PING\n")?;
    stream.flush()?;

    let mut buffer = String::new();
    let bytes = reader.read_line(&mut buffer)?;

    if bytes == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Server closed connection", ));
    }

    if buffer.trim() == "PONG" {
        Ok(start.elapsed().as_millis() as u64)
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Invalid PING response: {}", buffer)))
    }
}

fn send_command(
    mut stream: &TcpStream,
    reader: &mut BufReader<TcpStream>,
    command: &str
) -> io::Result<String>{
    stream.write_all(command.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;

    let mut buffer = String::new();
    let bytes = reader.read_line(&mut buffer)?;

    if bytes == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Server closed connection", ));
    }
    Ok(buffer)
}