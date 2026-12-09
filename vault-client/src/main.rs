use socket2::{Domain, Protocol, Socket, Type};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpStream, SocketAddr};

enum ConnectionResult {
    Exit,
    Lost,
}
 
fn main() -> io::Result<()>{
    //let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    //let mut reader = BufReader::new(stream.try_clone()?);
    // 
    let addr: SocketAddr = "127.0.0.1:7878".parse().unwrap();
    loop {
        
    }

    //читаем приветствие
    for _ in 0 .. 1  {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        print!("{}", line);
    }
    let stdin = io::stdin();
    loop {
        //показываем приветствие
        print!("vault> ");
        io::stdout().flush()?;

        let mut input = String::new();
        stdin.read_line(&mut input)?;
        let trimmed = input.trim();

        if trimmed.is_empty() {
            continue;
        }
        stream.write_all(trimmed.as_bytes())?;
        stream.write_all(b"\n")?;
        stream.flush()?;

        let mut buffer = String::new();
        let bytes = reader.read_line(&mut buffer)?;

        if bytes == 0 {
            println!("Server closed connection");
            return Ok(());
        }

        print!("{}", buffer);
        if trimmed.eq_ignore_ascii_case("EXIT") {
            break;
        }
    }
    Ok(())
}

fn connect(addr: &SocketAddr) -> io::Result<TcpStream> {
    let socket = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))?;

    // 
}