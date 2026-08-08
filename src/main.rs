use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::env;

fn handle_client(mut client_stream: TcpStream) {
    let mut buffer = [0; 4096];
    if let Ok(bytes_read) = client_stream.read(&mut buffer) {
        if bytes_read == 0 { return; }
        let request_str = String::from_utf8_lossy(&buffer[..bytes_read]);

        // Проверка здоровья от облака Render
        if request_str.starts_with("GET / ") || request_str.starts_with("GET /?") {
            let response = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 14\r\n\r\nTunnel is Alive";
            let _ = client_stream.write_all(response.as_bytes());
            return;
        }

        // ХИТРОСТЬ: Наш ИИ-код теперь САМ вытаскивает адрес сайта из твоего запроса!
        let target_host = request_str.lines()
            .find(|line| line.starts_with("Host:"))
            .map(|line| line.trim_start_matches("Host:").trim())
            .unwrap_or("yandex.ru"); // Если сайт не найден, маскируемся под Яндекс

        println!("[Инкапсуляция] Пробиваем белый список. Цель: {}", target_host);

        // Подключаемся к целевому сайту в обход блокировок через HTTP-порт 80
        let mut server_stream = match TcpStream::connect(format!("{}:80", target_host)) {
            Ok(stream) => stream,
            Err(_) => return,
        };

        // Отправляем легальный маскировочный POST-запрос, пряча внутри твой реальный трафик!
        let http_request = format!(
            "POST /upload HTTP/1.1\r\n\
             Host: {}\r\n\
             User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) CloudTunnel/1.0\r\n\
             Content-Type: application/octet-stream\r\n\
             Transfer-Encoding: chunked\r\n\
             Connection: keep-alive\r\n\r\n",
            target_host
        );

        if server_stream.write_all(http_request.as_bytes()).is_err() { return; }

        let mut server_clone = server_stream.try_clone().unwrap();
        let mut client_clone = client_stream.try_clone().unwrap();

        // Поток А: Пакуем твои пакеты в бесконечные POST-чанки
        thread::spawn(move || {
            let mut b = [0; 4096];
            while let Ok(br) = client_clone.read(&mut b) {
                if br == 0 { break; }
                let chunk = format!("{:X}\r\n", br);
                if server_clone.write_all(chunk.as_bytes()).is_err() { break; }
                if server_clone.write_all(&b[..br]).is_err() { break; }
                if server_clone.write_all(b"\r\n").is_err() { break; }
            }
        });

        // Поток Б: Возвращаем чистый ответ обратно на твой ПК
        let mut b = [0; 4096];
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
    println!("[Успех] Универсальный Rust-сервер запущен на адресе: {}", address);

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            thread::spawn(move || {
                handle_client(stream);
            });
        }
    }
}
