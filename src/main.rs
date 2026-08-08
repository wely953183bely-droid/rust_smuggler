use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::env;

fn handle_client(mut client_stream: TcpStream) {
    let mut buffer = [0; 16384];
    if let Ok(bytes_read) = client_stream.read(&mut buffer) {
        if bytes_read == 0 { return; }
        let request_str = String::from_utf8_lossy(&buffer[..bytes_read]);

        // Health Check для Render
        if request_str.starts_with("GET / ") || request_str.starts_with("GET /?") {
            let response = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 14\r\n\r\nTunnel is Alive";
            let _ = client_stream.write_all(response.as_bytes());
            return;
        }

        // Вытаскиваем целевой хост (например, ://youtube.com)
        let target_host = request_str.lines()
            .find(|line| line.starts_with("Host:"))
            .map(|line| line.trim_start_matches("Host:").trim())
            .unwrap_or("yandex.ru");

        // Если хост содержит порт (например, youtube.com:443), убираем его для подключения
        let clean_host = target_host.split(':').next().unwrap_or(target_host);

        // Подключаемся к реальному сайту на порт 443 (HTTPS)
        let mut server_stream = match TcpStream::connect(format!("{}:443", clean_host)) {
            Ok(stream) => stream,
            Err(_) => return,
        };

        // Если клиент просил CONNECT, мы симулируем успешное прокси-подключение для него
        if request_str.starts_with("CONNECT") {
            let success_resp = "HTTP/1.1 200 Connection Established\r\n\r\n";
            if client_stream.write_all(success_resp.as_bytes()).is_err() { return; }
        } else {
            // Если это был обычный HTTP-запрос, прокидываем его сайту
            if server_stream.write_all(&buffer[..bytes_read]).is_err() { return; }
        }

        // Запускаем классический двусторонний мост между Германией и YouTube
        let mut server_clone = server_stream.try_clone().unwrap();
        let mut client_clone = client_stream.try_clone().unwrap();

        thread::spawn(move || {
            let mut b = [0; 16384];
            while let Ok(br) = client_clone.read(&mut b) {
                if br == 0 { break; }
                if server_clone.write_all(&b[..br]).is_err() { break; }
            }
        });

        let mut b = [0; 16384];
        while let Ok(br) = server_stream.read(&mut b) {
            if br == 0 { break; }
            if client_stream.write_all(&b[..br]).is_err() { break; }
        }
    }
}

fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "10000".to_string());
    let address = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&address).unwrap();
    println!("Universal proxy server running on {}", address);

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            thread::spawn(move || {
                handle_client(stream);
            });
        }
    }
}
