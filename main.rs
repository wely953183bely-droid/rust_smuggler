use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::env;

fn handle_client(mut client_stream: TcpStream, target_host: &str) {
    let mut buffer = [0; 4096];
    
    // Читаем первое приветствие от клиента
    if let Ok(bytes_read) = client_stream.read(&mut buffer) {
        if bytes_read == 0 { return; }
        let request_str = String::from_utf8_lossy(&buffer[..bytes_read]);

        // ХИТРОСТЬ: Если робот Render проверяет, жив ли сервер (Health Check)
        // Мы вежливо отвечаем ему как обычный сайт: 200 OK!
        if request_str.starts_with("GET /") {
            let response = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 14\r\n\r\nTunnel is Alive";
            let _ = client_stream.write_all(response.as_bytes());
            return;
        }

        // Если прилетел реальный трафик обхода — включаем маскировку под POST-запрос к Яндексу!
        println!("[Rust-Облако] Пробиваем фильтр через маскировку...");
        let mut server_stream = match TcpStream::connect(format!("{}:80", target_host)) {
            Ok(stream) => stream,
            Err(_) => return,
        };

        let http_request = format!(
            "POST /upload HTTP/1.1\r\n\
             Host: {}\r\n\
             User-Agent: Mozilla/5.0 (Cloud-Smuggler)\r\n\
             Content-Type: application/octet-stream\r\n\
             Transfer-Encoding: chunked\r\n\
             Connection: keep-alive\r\n\r\n",
            target_host
        );

        if server_stream.write_all(http_request.as_bytes()).is_err() { return; }

        let mut server_clone = server_stream.try_clone().unwrap();
        let mut client_clone = client_stream.try_clone().unwrap();

        // Поток А: Упаковываем твои пакеты в chunk-формат и шлем сквозь Яндекс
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

        // Поток Б: Возвращаем зашифрованный ответ обратно тебе на ПК
        let mut b = [0; 4096];
        while let Ok(br) = server_stream.read(&mut b) {
            if br == 0 { break; }
            if client_stream.write_all(&b[..br]).is_err() { break; }
        }
    }
}

fn main() {
    // В облаке Render порт выдается динамически через переменную окружения PORT
    // Если переменной нет (запуск на ПК) — включаем стандартный порт 10000
    let port = env::var("PORT").unwrap_or_else(|_| "10000".to_string());
    let address = format!("0.0.0.0:{}", port);
    
    let listener = TcpListener::bind(&address).unwrap();
    println!("[Успех] Твой личный Rust-сервер запущен на адресе: {}", address);

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            thread::spawn(move || {
                handle_client(stream, "yandex.ru");
            });
        }
    }
}
