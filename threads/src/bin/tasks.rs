use std::thread::{self, JoinHandle};

fn split(arr: &Vec<i32>, count: usize) -> Vec<Vec<i32>> {
    let part_len = arr.len() / (count - 1);
    let mut parts = vec![];
    for i in 0..count - 1 {
        let part = arr[i * part_len..i * part_len + part_len].to_vec();
        parts.push(part);
    }
    let part = arr[part_len * (count - 1)..].to_vec();
    parts.push(part);
    parts
}

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
    let parts = split(&v, 5);

    let mut handles = vec![];
    for p in parts {
        let handle: JoinHandle<i32> = thread::spawn(move || p.iter().sum());
        handles.push(handle);
    }
    let mut summa = 0i32;
    for handle in handles {
        summa += handle.join().unwrap();
    }

    println!("Сумма {}", summa);
}
