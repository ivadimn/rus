#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(unused_assignments)]
#![allow(unused_mut)]


use std::{fmt::Display, io::Write};
use std::time::{ Instant, self };

use chrono::{DateTime, Utc};

fn print_pair<T: Display>(a: T, b: T) {
    // ваш код здесь
    println!("{},{}", a, b);
}

fn largest<T: PartialOrd + Ord>(list: &[T]) -> &T {
    // ваш код здесь
    list.iter().max().unwrap()
}

#[macro_export]
macro_rules! say_hello {
    () => {
        println!("Hello world!");
    };
}

#[macro_export]
macro_rules! say {
    ($msg:expr) => {
        println!("{}", $msg);
    };
}

macro_rules! log {
    ($LEVEL:expr, $msg:expr ) => {
       println!("[{}] {}", $LEVEL, $msg);
    };
}

trait Sensor {
    fn read_event(&self);
}

struct TemperatureSensor;
struct DoorSensor;

impl Sensor for TemperatureSensor {
    fn read_event(&self) {
        println!("Температура: 23С");
    }
}

impl Sensor for DoorSensor {
    fn read_event(&self) {
        println!("Дверь открыта");
    }
}

trait Logger {
    fn log(&mut self, message: &str);
    fn now(&self) -> String {
        let now: DateTime<Utc> = Utc::now();
        // Форматирование по произвольному шаблону
        //let formatted = now.format("%Y-%m-%d %H:%M:%S").to_string();
        // Готовый формат RFC 3339
        now.to_rfc3339()
    }
}

struct ConsoleLogger {
    dest: Box<dyn Write>,
    formatter: Option<Box<dyn Fn(&str) -> String>>,
}

struct MemoryLogger {
    dest: Vec<String>,
    formatter: Option<Box<dyn Fn(&str) -> String>>,
}

impl Logger for ConsoleLogger {
    fn log(&mut self, message: &str) {
        let now  = self.now();
        let msg = match &self.formatter {
            Some(formatter) => formatter(message),
            None => message.to_string(),
        };
        let _ = writeln!(&mut self.dest, "{} {}", now, msg);
    }
}

impl Logger for MemoryLogger {
    fn log(&mut self, message: &str) {
        let now = self.now();
        let msg = match &self.formatter {
            Some(formatter) => formatter(message),
            None => message.to_string(),
        };
        self.dest.push(format!("{} {}", now, msg));
    }
}

impl ConsoleLogger {
    fn new(formatter: Option<Box<dyn Fn(&str)-> String>>) -> Self {
        Self {
            dest: Box::new(std::io::stdout()),
            formatter
        }
    }
}

impl MemoryLogger {
    fn new(formatter: Option<Box<dyn Fn(&str)-> String>>) -> Self {
        Self {
            dest: Vec::new(),
            formatter
        }
    }
}

fn main() {

    let formater = |msg: &str| msg.to_uppercase();
    
    let mut logs: Vec<Box<dyn Logger>> = 
        vec![Box::new(ConsoleLogger::new(Some(Box::new(formater))) ),
            Box::new(MemoryLogger::new(Some(Box::new(formater))) )];

    for log in logs.iter_mut() {
        log.log("message to logger");
    }
}