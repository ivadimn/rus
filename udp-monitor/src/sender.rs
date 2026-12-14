use crate::{debug, info, trace, warn, init_logger, RoomMetrics};
use bincode;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

// #[cfg(feature = "logging")]
// use log::info;


pub struct MetricsSender {
    socket: UdpSocket,
}

impl MetricsSender {
    pub fn new(bind_addr: &str) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(bind_addr)?;

        // инициализация логгера
        init_logger();

        info!("MetricsSender создан на адресе {}", bind_addr);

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
        debug!("Отправка {} байт на {}", encoded.len(), target_addr);
        // send_to отправляет датаграмму на указанный адрес
        // в отличие от Tcp здесь нет соединения - каждый вызов независим
        let sent_bytes = self.socket.send_to(&encoded, target_addr)?;

        trace!("Успешно отправлено {} байт", sent_bytes);

        Ok(())
    }

    pub fn start_broadcasting(
        self,
        target_addr: String,
        interval_ms: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        info!(
            "Запуск трансляции метрик на {} каждые {}ms",
            target_addr, interval_ms
        );

        // Информация о включённых фичах
        #[cfg(feature = "random")]
        info!("✅ Фича 'random' активна - используется rand для генерации данных");

        #[cfg(not(feature = "random"))]
        warn!("✅ Фича 'random' отключена - используется детерминистическая енерация данных");

        let mut counter = 0usize;

        loop {

            counter += 1;
            debug!("Генерация метрик #{}", counter);

            let metrics = RoomMetrics::random();
            trace!("Сгенерированные метрики: {:?}", metrics);

            match self.send_to(&metrics, &target_addr) {
                Ok(()) => {
                    info!(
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

                    // Логирование тревожных состояний
                    if metrics.door_open {
                        warn!("🚨 Обнаружена открытая дверь!");
                    }
                    if metrics.temperature > 30.0 {
                        warn!("⚠️  Высокая температура: {:.1}°C", metrics.temperature);
                    }

                    // Демонстрация фичи sqlite
                    #[cfg(feature = "sqlite")]
                    {
                        debug!("SQL-запрос: {}", metrics.to_sql());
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
