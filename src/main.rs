use std::{process::ExitCode};

use rustis::server;

#[tokio::main]
async fn main() -> ExitCode {
    match server::run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Ошибка: {message}");
            ExitCode::FAILURE
        }
    }
}
