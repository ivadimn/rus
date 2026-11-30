use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0usize));

    let c1 = Arc::clone(&counter);
    let h1 = thread::spawn(move || {
        let mut n = c1.lock().unwrap();
        *n += 1;
    });

    let c2 = Arc::clone(&counter);
    let h2 = thread::spawn(move || {
        let mut n = c2.lock().unwrap();
        *n += 1;
    });

    h1.join().unwrap();
    h2.join().unwrap();
    // Здесь ожидаем 2 — при условии, что других инкрементов нет.
    println!("{:?}", counter);
}
