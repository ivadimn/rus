use crate::{RoomMetrics, init_logger, info, error, debug, trace, warn};
use bincode;
use std::net::{UdpSocket, SocketAddr};
use std::sync::mpsc;
use std::thread;


pub trait Receiver: Send + Sync {
    fn start_with_channel(
        self: Box<Self>
    ) -> (
        thread::JoinHandle<()>,
        mpsc::Receiver<(RoomMetrics, SocketAddr)>
    );
}

pub struct MetricsReceiver {
    pub socket: UdpSocket,
}

impl MetricsReceiver {
    pub fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(bind_addr)?;

        init_logger();

        info!("MetricsReceiver создан на адресе {}", bind_addr);
        Ok(Self { socket })
    }
   
    
    //НОВЫЙ МЕТОД запускает приём в отдельном потоке и возращает канал для получения данных
    pub fn start_with_channel(
        self,
    ) -> (thread::JoinHandle<()>, mpsc::Receiver<(RoomMetrics, std::net::SocketAddr)>) {
        let (tx, rx) = mpsc::channel();
        
        info!("Запуск приёмника в отдельном потоке с каналом");
        
        let handle = thread::spawn(move || {
            if let Err(e) = self.receive_loop_with_channel(tx) {
                error!("Ошибка в receive_loop_with_channel: {}", e);
            }
        });
        
        (handle, rx)
    }

    fn receive_loop_with_channel(
        self,
        tx: mpsc::Sender<(RoomMetrics, std::net::SocketAddr)>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut buf = [0u8; 1024];
        let mut packet_count = 0;

        info!("Цикл приёма данных активирован");

        loop {
            debug!("Ожидание данных...");
            match self.socket.recv_from(&mut buf) {
                Ok((size, src_addr)) => {
                    packet_count += 1;
                    trace!("Получено {} байт от {}", size, src_addr);
                    
                    match bincode::deserialize::<RoomMetrics>(&buf[..size]) {
                        Ok(metrics) => {
                            debug!("Успешная десериализация пакета #{}", packet_count);
                            
                            // Логирование важных событий
                            if metrics.door_open {
                                warn!("🚨 Получены данные с открытой дверью от {}", src_addr);
                            }
                            
                            // Отправляем данные в основной поток
                            if tx.send((metrics, src_addr)).is_err() {
                                warn!("Канал закрыт, завершение потока приёма");
                                break;
                            }
                            
                            trace!("Метрики отправлены в канал");
                        }
                        Err(e) => {
                            error!("Ошибка десериализации пакета #{}: {}", packet_count, e);
                            debug!("Сырые данные: {:?}", &buf[..size]);
                        }
                    }
                }
                Err(e) => {
                    error!("Ошибка получения данных: {}", e);
                }
            }
        }
        
        info!("Цикл приёма данных завершён. Обработано пакетов: {}", packet_count);
        Ok(())
    }
}

impl Receiver for MetricsReceiver {
    fn start_with_channel(
        self: Box<Self>
    ) -> (
        thread::JoinHandle<()>,
        mpsc::Receiver<(RoomMetrics, SocketAddr)>
    )
    {
        MetricsReceiver::start_with_channel(*self)
    }
}