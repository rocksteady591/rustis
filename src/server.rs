use std::{
    io,
    sync::{Arc, Mutex},
};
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

    let data = Arc::new(Mutex::new(Data::default()));
    loop {
        let (mut socket, peer) = listener.accept().await?;
        println!("Новое подключение {peer}");
        let data_clone = Arc::clone(&data);
        tokio::spawn(async move {
            if let Err(err) = handle_connection(socket, data_clone).await {
                eprintln!("Ошибка соединения с {peer}: {err}");
            }
        });
    }
}

async fn handle_connection(mut socket: TcpStream, data: Arc<Mutex<Data>>) -> io::Result<()> {
    let hello_response = String::from("Вы подключились успешно\n");
    socket.write_all(hello_response.as_bytes()).await?;

    let (r, mut w) = socket.into_split();
    let mut reader = BufReader::new(r);
    loop {
        let mut line = String::new();
        let bytes_read = { reader.read_line(&mut line).await? };

        if bytes_read == 0 {
            continue;
        }
        let res = {
            let mut ref_data = data.lock().unwrap();
            parser::parse(line, &mut ref_data)
        };

        match res {
            Ok(()) => {
                let response = String::from("Операция выполнена успешно\n");
                w.write_all(response.as_bytes()).await?;
            }
            Err(err) => {
                let response = format!("Операция не выполнена: {err}\n");
                w.write_all(response.as_bytes()).await?;
            }
        }
    }
}
