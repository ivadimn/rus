#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(unused_assignments)]
#![allow(unused_mut)]


use std::fmt::Display;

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

fn main() {
    let sensors: Vec<Box<dyn Sensor>> = 
        vec![Box::new(TemperatureSensor),
            Box::new(DoorSensor),];

    for sensor in sensors {
        sensor.read_event();
    }
}