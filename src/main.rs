use zmq;

fn main() {
    let ctx = zmq::Context::new();
    let subscriber = ctx.socket(zmq::SUB).unwrap();
    subscriber.connect("tcp://localhost:8000").unwrap();
    subscriber.set_subscribe(b"Hello").unwrap();

    loop {
        match subscriber.recv_string(0) {
            Ok(Ok(text)) => println!("Received text: {}", text),
            Ok(Err(_)) => println!("Failure !!"),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

}
