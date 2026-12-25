use std::io;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

use crate::{core::Data, parser};

struct Session {
    data: Data,
}

pub async fn run() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Сервер слушает на 127.0.0.1:8080");

    loop {
        let (mut socket, peer) = listener.accept().await?;
        println!("Новое подключение {peer}");
        tokio::spawn(async move {
            if let Err(err) = handle_connection(socket).await {
                eprintln!("Ошибка соединения с {peer}: {err}");
            }
        });
    }
}

async fn handle_connection(mut socket: TcpStream) -> io::Result<()> {
    let hello_response = String::from("Вы подключились успешно\n");
    socket.write_all(hello_response.as_bytes()).await?;
    let mut data = Data::default();
    loop {
        let mut line = String::new();
        let bytes_read = {
            let mut reader = BufReader::new(&mut socket);
            reader.read_line(&mut line).await?
        };

        if bytes_read == 0 {
            continue;
        }
        let res = parser::parse(line, &mut data);
        match res {
            Ok(()) => {
                let response = String::from("Операция выполнена успешно\n");
                socket.write_all(response.as_bytes()).await?;
            }
            Err(err) => {
                let response = format!("Операция не выполнена: {err}\n");
                socket.write_all(response.as_bytes()).await?;
            }
        }
    }
}

