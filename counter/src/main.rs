use std::sync::{Arc, Mutex};
use std::thread;
use tokio;

#[tokio::main]
async fn main() {
    //let worker: i32 = 10;
    let counter: Arc<Mutex<i32>> = Arc::new(Mutex::new(0));
    let mut handler = vec![];

    for _i in 0..10 {
        let data = counter.clone();
        let handle = thread::spawn(move || {
            for _i in 0..1000 {
                // println!("Thread {}: {}", i, data.lock().unwrap());
                //increment the counter
                let mut num = data.lock().unwrap();
                *num += 1;
            }
        });

        handler.push(handle);
    }

    for handle in handler {
        handle.join().unwrap();
    }

    println!("Final counter value: {}", *counter.lock().unwrap());

    let async_counter = async_counter().await;
    println!("Final async counter value: {}", async_counter);
}

async fn async_counter() -> i32 {
    let counter = Arc::new(tokio::sync::Mutex::new(0));
    let mut handler = vec![];

    for _i in 0..10 {
        for _i in 0..1000 {
            let data = counter.clone();
            let handle = tokio::spawn(async move {
                let mut num = data.lock().await;
                *num += 1;
            });
            handler.push(handle);
        }
    }

    for handle in handler {
        handle.await.unwrap();
    }

    counter.lock().await.clone() // Clone the value to return it
}
