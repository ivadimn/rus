use std::sync::atomic::{ AtomicU32, Ordering} ;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let cnt = AtomicU32::new(0);
    let cnt_arc = Arc::new(cnt);
    let cnt_clone = cnt_arc.clone();
    let jh = thread::spawn(move||{
        for _ in 0 .. 100_000 {
            cnt_clone.fetch_sub(1, Ordering::Relaxed);
        }
    });
    for _ in 0 .. 100_000  {
        cnt_arc.fetch_add(1, Ordering::Relaxed);
    }

    jh.join().unwrap();
    println!("{:?}", cnt_arc);
}
