use std::net::{TcpStream};
use std::io::{BufReader, Error};

pub struct Client {
    reader: BufReader<TcpStream>,
    stream: TcpStream,
}

impl Client {
    pub fn new(addr: &str) -> Result<Self, Error> {

        let stream = TcpStream::connect(addr)?;
        let reader = BufReader::new(stream.try_clone()?);
        Ok(Self {reader, stream })

    }

    pub fn session(&mut self) -> Result<(), Error> {

        
        Ok(())
    }
}