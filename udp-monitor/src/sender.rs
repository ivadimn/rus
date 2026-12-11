use crate::metrics::RoomMetrics;
use bincode;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

pub struct MetricsSender {
    socket: UdpSocket,
}

impl MetricsSender {
    pub fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(bind_addr)?;
        Ok(Self { socket })
    }

    pub fn send_to(&self, 
        metrics: &RoomMetrics,
        target_addr: &str, 
    ) -> Result<(), Box<dyn std::error::Error>> {
        // bincode упаковывает структуру RoomMetrics
        // UdpSocket умеет отправлять только срез байт
        let encoded = bincode::serialize(metrics)?;
        // send_to отправляет датаграмму на указанный адрес
        // в отличие от Tcp здесь нет соединения - каждый вызов независим
        self.socket.send_to(&encoded, target_addr)?;
       Ok(()) 
    }

    pub fn start_broadcasting(
        self,
        target_addr: String,
        interval_ms: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!(
            "Имитатор датчиков"
        )
    }
}

