use std::net::UdpSocket;

pub struct Sender {
    pub socket: UdpSocket,
}

// создаём сокет для передачи сообщнений
impl Sender {
    pub fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(bind_addr)?;

        Ok(Self {socket})
    }

    //сообщения посылаютяс в конкретный адрес
    pub fn send_to(&self, target_addr: &str, data: &String) -> Result<(), std::io::Error> {
        let sent_bytes = self.socket.send_to(data.as_bytes(), target_addr)?;

        Ok(())
    }

    pub fn start_sending(&self, 
        target_addr: &str,
        interval: u64,
    ) -> Result<(), std::io::Error> {

        

        Ok(())
    }
    
}