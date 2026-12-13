use crate::RoomMetrics;
use bincode;
use std::net::UdpSocket;
use std::sync::mpsc;
use std::thread;

pub struct MetricsReceiver {
    pub socket: UdpSocket,
}

impl MetricsReceiver {
    pub fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(bind_addr)?;
        println!("Ресивер запущен на: {}", bind_addr);
        Ok(Self { socket })
    }

    //старый метод для простого запуска
    pub fn start_in_thread(self) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            if let Err(e) = self.receive_loop() {
                eprintln!("Ошибка в receive_loop: {}", e);
            }
        })
    }

    // метод с циклом для получения метрик
    pub fn receive_loop(self) -> Result<Self, Box<dyn std::error::Error>> {
        let mut buf = [0u8; 1024];

        println!("Ожидание данных...");

        loop {
            // recv_from блокирует поток до прихода следующей датаграммы
            // возвращает количество байт и адрес отправителя
            // Адрес важен - именно так мы знаем, от какого датчика пришли данные
            match self.socket.recv_from(&mut buf) {
                Ok((size, src_addr)) => match bincode::deserialize::<RoomMetrics>(&buf[..size]) {
                    Ok(metrics) => {
                        println!(
                            "[{}] Получено от {}: {:.1}C, {:.1}% влажности, {:.1}% CO2",
                            metrics.formatted_time(),
                            src_addr,
                            metrics.temperature,
                            metrics.humidity,
                            metrics.co2_level,
                        )
                    }
                    Err(e) => {
                        eprintln!("Ошибка десериализации: {}", e);
                    }
                },
                Err(e) => {
                    eprintln!("Ошибка получения данных: {}", e)
                }
            }
        }
    }

    //НОВЫЙ МЕТОД запускает приём в отдельном потоке и возращает канал для получения данных
    pub fn start_with_channel(
        self,
    ) -> (
        thread::JoinHandle<()>,
        mpsc::Receiver<(RoomMetrics, std::net::SocketAddr)>,
    ) {
        let (tx, rx) = mpsc::channel();

        let handle = thread::spawn(move || {
            if let Err(e) = self.receive_loop_with_channel(tx) {
                eprintln!("Ошибка в receive_loop_with_channel: {}", e);
            }
        });
        (handle, rx)
    }

    //цикл приёма с отправкой в канал
    fn receive_loop_with_channel(
        self,
        tx: mpsc::Sender<(RoomMetrics, std::net::SocketAddr)>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut buf = [0u8; 1024];

        println!("Канал приёма данных активирован");

        loop {
            match self.socket.recv_from(&mut buf) {
                Ok((size, src_addr)) => match bincode::deserialize::<RoomMetrics>(&buf[..size]) {
                    Ok(metrics) => {
                        if tx.send((metrics, src_addr)).is_err() {
                            println!("Канал закрыт, завершение потока приёма");
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("Ошибка десериализации: {}", e);
                    }
                },
                Err(e) => {
                    eprintln!("Ошибка получения данных: {}", e);
                }
            }
        }
        Ok(())
    }
}
