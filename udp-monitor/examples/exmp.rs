use udp_monitor::RoomMetrics;

fn main() {
    println!("Демонстрация работы features");
    println!("===============================");

    // Генерируем тестовые метрики
    let metrics = RoomMetrics::random();

    println!("Сгенерированные метрики:");
    println!("  Температура: {:.1}°C", metrics.temperature);
    println!("  Влажность: {:.1}%", metrics.humidity);
    println!("  Давление: {:.1}hPa", metrics.pressure);
    println!(
        "  Дверь: {}",
        if metrics.door_open {
            "открыта"
        } else {
            "закрыта"
        }
    );

    // Показываем, какие фичи активны
    #[cfg(feature = "random")]
    println!("\nФича 'random' активна");

    #[cfg(feature = "pretty-output")]
    println!("Фича 'pretty-output' активна");

    #[cfg(feature = "sqlite")]
    println!("\nФича 'sqlite' активна");

    #[cfg(not(feature = "random"))]
    println!("\nФича 'random' отключена");

    #[cfg(not(feature = "pretty-output"))]
    println!("Фича 'pretty-output' отключена");

    #[cfg(not(feature = "sqlite"))]
    println!("Фича 'sqlite' отключена");

    // Демонстрация фичи pretty-output
    #[cfg(feature = "pretty-output")]
    {
        println!("\n pretty-output:");
        println!("{}", metrics.pretty_print());
    }
}