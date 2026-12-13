use crate::RoomMetrics;
use bincode;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

#[cfg(feature = "logging")]
use log::info;


pub struct MetricsSender {
    socket: UdpSocket,
}

impl MetricsSender {
    pub fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(bind_addr)?;
        Ok(Self { socket })
    }

    pub fn send_to(
        &self,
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
            "Имитатор датчиков запущен. Отправка на {} каждые {}ms",
            target_addr, interval_ms
        );

        // Информация о включённых фичах
        #[cfg(feature = "random")]
        println!("✅ Фича 'random' активна - используется rand для генерации данных");

        loop {
            let metrics = RoomMetrics::random();
            match self.send_to(&metrics, &target_addr) {
                Ok(()) => {
                    println!(
                        "[{}] Отправлено: {:.1}C {:.1}% влажности, давление: {:.1}hPa, CO2: {:.1} дверь: {}",
                        metrics.formatted_time(),
                        metrics.temperature,
                        metrics.humidity,
                        metrics.pressure,
                        metrics.co2_level,
                        if metrics.door_open {
                            "открыта"
                        } else {
                            "закрыта"
                        },
                    );

                    #[cfg(feature = "sqlite")]
                    {
                        println!("SQL: INSERT INTO metrics (timestamp, temperature, 
                                humidity, pressure, co2_level, door_open) 
                                VALUES ({}, {:.1}, {:.1}, {:.1}, {:.1}, {})",
                                metrics.formatted_time(),
                                metrics.temperature,
                                metrics.humidity,
                                metrics.pressure,
                                metrics.co2_level,
                                metrics.door_open
                            );
                    }
                   
                    // Демонстрация фичи pretty-output
                    #[cfg(feature = "pretty-output")]
                    {
                        println!("   💾 pretty-output: {}", metrics.pretty_print());
                    }
                }
                Err(e) => {
                    eprintln!("Ошибка отправки: {}", e);
                }
            }
            thread::sleep(Duration::from_millis(interval_ms));
        }
    }
}
