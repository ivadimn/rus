use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomMetrics {
    pub timestamp: u64,
    pub temperature: f32,
    pub humidity: f32,
    pub pressure: f32,
    pub co2_level: f32,
    pub door_open: bool,
}

impl RoomMetrics {
    pub fn new(
        temperature: f32,
        humidity: f32,
        pressure: f32,
        co2_level: f32,
        door_open: bool,
    ) -> Self {
        Self {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            temperature,
            humidity,
            pressure,
            co2_level,
            door_open,
        }
    }
    #[cfg(feature = "random")]
    pub fn random() -> Self {
        use rand::Rng;
        // let mut rng = rand::rng();

        // Self::new(
        //     rng.random_range(18.0..25.0),
        //     rng.random_range(30.0..60.0),
        //     rng.random_range(980.0..1020.0),
        //     rng.random_range(10.0..30.0),
        //     rng.random_bool(0.1),
        // )

        let mut rng = rand::thread_rng();

        Self::new(
            rng.gen_range(18.0..25.0),
            rng.gen_range(30.0..60.0),
            rng.gen_range(980.0..1020.0),
            rng.gen_range(10.0..30.0),
            rng.gen_bool(0.1), // 10% chance door is open
        )
    }

    #[cfg(not(feature = "random"))]
    pub fn random() -> Self {
        use std::{collections::hash_map::DefaultHasher, hash::{Hash, Hasher}};

        let mut hasher = DefaultHasher::new();
        SystemTime::now().hash(&mut hasher);
                
        let hash = hasher.finish();

        Self::new(
            20.0 + ((hash % 1000) as f32 / 100.0),
            40.0 + ((hash % 1000) as f32 / 50.0),
            1000.0 + ((hash % 400) as f32 - 200.0),
            10.0 + ((hash % 1000) as f32 / 100.0),
            (hash % 10) == 0,
        )
    }

    pub fn formatted_time(&self) -> String {
        format!("{}s", self.timestamp)
    }

    // Дополнительный метод, доступный только с фичей "pretty-output"
    #[cfg(feature = "pretty-output")]
    pub fn pretty_print(&self) -> String {
        format!(
            "┌─ Метрики [{} с] ─────────────────\n│ Температура : {:.1}°C\n│ Влажность   : {:.1}%\n│ Давление    : {:.1} hPa\n│ CO2         : {:.1}%\n│ Дверь       : {}\n└──────────────────────────────────",
            self.timestamp,
            self.temperature,
            self.humidity,
            self.pressure,
            self.co2_level,
            if self.door_open {
                "ОТКРЫТА"
            } else {
                "закрыта"
            }
        )
    }
}
