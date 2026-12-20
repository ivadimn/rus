use std::net::{TcpListener, TcpStream};

pub struct Server {
    bind_addr: String,

}

impl Server {
    pub fn new(bind_addr: &str) -> Self {
        Self { bind_addr: bind_addr.to_string() }
    }

    pub fn start(&self) -> Result<(), std::io::Error> {
        let listener = TcpListener::bind(&self.bind_addr)?;
        println!("Server started...");
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    println!("Connection established");
                                       
                },
                Err(e) => return Err(e)
            }
        }
        Ok(())
    }
}