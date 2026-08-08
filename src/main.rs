use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_browser(mut browser_stream: TcpStream) {
    let mut buffer = [0; 8192];
    if let Ok(bytes_read) = browser_stream.read(&mut buffer) {
        if bytes_read == 0 { return; }
        
        let p1 = "rust-smuggler";
        let p2 = ".onrender.com:80";
        let url = format!("{}{}", p1, p2);

        let mut cloud_stream = match TcpStream::connect(&url) {
            Ok(stream) => stream,
            Err(_) => return,
        };

        if cloud_stream.write_all(&buffer[..bytes_read]).is_err() { return; }

        let mut response_buffer = [0; 8192];
        if let Ok(cloud_bytes) = cloud_stream.read(&mut response_buffer) {
            if cloud_bytes > 0 {
                let _ = browser_stream.write_all(&response_buffer[..cloud_bytes]);
            }
        }
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:1080").unwrap();
    println!("Hopping client is running on port 1080");

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            thread::spawn(move || {
                handle_browser(stream);
            });
        }
    }
}
