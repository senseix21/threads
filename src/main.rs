use tokio;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut handler = vec![];

    for i in 0..10 {
        let handle = tokio::spawn(async move {
            println!("Hello from task {}", i);
        });

        handler.push(handle);
    }
    for handle in handler {
        handle.await.unwrap();
    }
}
