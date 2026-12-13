use udp_monitor::MetricsReceiver;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bind_addr = "127.0.0.1:8080";

    println!("Запуск системы мониторинга банковского хранилища");
    println!("Прослуштвание адреса: {}", bind_addr);
    println!("------------------------------------------------");

    let receiver = MetricsReceiver::new(bind_addr)?;
    let (receiver_handle, metrix_rx) = receiver.start_with_channel();

    println!("Система мониторинга запущена. Ожидание данных...");
    println!("Нажмите Ctrl-C для остановки");

    let mut total_received = 0;

    loop {
        match metrix_rx.recv() {
            Ok((metrics, _src_addr)) => {
                total_received += 1;
                let alert_status = if metrics.door_open {
                    "ТРЕВОГА: ДВЕРЬ ОТКРЫТА"
                } else if metrics.temperature > 30.0 {
                    "ВНИМАНИЕ: Высокая температура"
                } else if metrics.humidity > 70.0 {
                    "ВНИМАНИЕ: Высокая влажность"
                } else {
                    "Норма"
                };
                eprintln!(
                    "[#{:03}] {} | Темп: {:.1}C | Влажн: {:.1}% | Давл: {:.1}hPa | CO2: {:.1} | Дверь: {} | {}",
                    total_received,
                    metrics.formatted_time(),
                    metrics.temperature,
                    metrics.humidity,
                    metrics.pressure,
                    metrics.co2_level,
                    if metrics.door_open {
                        "ОТКРЫТА"
                    } else {
                        "Зарыта"
                    },
                    alert_status
                );
            }
            Err(_) => {
                println!("Канал закрыт. Завершение работы.");
                break;
            }
        }
    }
    let _ = receiver_handle.join();
    println!("Итог: получено {} пакетов данных", total_received);

    Ok(())
}
