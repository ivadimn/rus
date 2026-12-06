#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![allow(unused_imports)]

use std::thread;
use std::sync::{mpsc, Mutex, Arc};
use std::time::Duration;

fn firts_char_to_upper(word: &str) -> String {
    let word = String::from(word);
    word.chars()
        .enumerate()
        .map(|(i, ch)| {
            if i == 0 {
                ch.to_uppercase().next().unwrap()
            } else {
                ch
            }
        })
        .collect::<String>()
}

fn channels() {
    let (tx, rx) = mpsc::channel();
    let tx1 = tx.clone();
    thread::spawn(move || {
       let vals = vec![
           String::from("Hi"),
           String::from("from"),
           String::from("the"),
           String::from("thread"),
       ];
       for val in vals {
           tx1.send(val).unwrap();
           thread::sleep(Duration::from_secs(1));
       }
    });

    thread::spawn(move || {
       let vals = vec![
           String::from("more"),
           String::from("messages"),
           String::from("for"),
           String::from("you"),
       ];
       for val in vals {
           tx.send(val).unwrap();
           thread::sleep(Duration::from_secs(1));
       }
    });

    for recived in rx {
        println!("Got: {}", recived);
    }
}

fn main() {
    let counter = Arc::new(Mutex::new(0));
        let mut handles = vec![];
    
        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            let handle = thread::spawn(move || {
                let mut num = counter.lock().unwrap();
    
                *num += 1;
            });
            handles.push(handle);
        }
    
        for handle in handles {
            handle.join().unwrap();
        }
    
        println!("Result: {}", *counter.lock().unwrap());
}
