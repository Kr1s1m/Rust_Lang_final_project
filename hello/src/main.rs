use std::net::TcpListener;
fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();//TODO: must be handled properly

    for stream in listener.incoming() {
        let stream = stream.unwrap();//TODO: must be handled properly

        println!("Connection established!");
    }
}
