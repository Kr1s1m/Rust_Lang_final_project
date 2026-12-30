use std::{
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();//TODO: must be handled properly

    for stream in listener.incoming() {
        let stream = stream.unwrap();//TODO: must be handled properly

        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    //BufReader implements the std::io::BufRead trait
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())//TODO: must be handled properly
        //The browser signals the end of an HTTP request by sending two newline characters in a row,
        //to get one request from the stream, we take lines until we get a line that is the empty string
        .take_while(|line| !line.is_empty())
        .collect();
    //printing the collected lines using pretty debug formatting
    //so that we can take a look at the instructions the web browser is sending to our server
    println!("Request: {http_request:#?}");
}
