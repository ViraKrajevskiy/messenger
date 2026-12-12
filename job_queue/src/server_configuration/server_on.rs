use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

use super::command_handler::process_command;
use crate::queue::JobQueue;

pub fn main_server_function() -> io::Result<()> {
    // Настройка адреса сервера. Сервер обрабатывает подключения по одному,
    // поэтому команда от следующего клиента ждёт завершения текущей.
    let listener = TcpListener::bind("127.0.0.1:5757")?;
    let mut queue = JobQueue::load_from_file()?;

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream, &mut queue) {
                    eprintln!("Ошибка клиента: {error}");
                }
            }
            Err(error) => eprintln!("Ошибка подключения: {error}"),
        }
    }

    Ok(())
}

pub fn handle_connection(stream: TcpStream, queue: &mut JobQueue) -> io::Result<()> {
    handle_connection_with_save(stream, queue, JobQueue::save_to_file)
}

fn handle_connection_with_save(
    mut stream: TcpStream,
    queue: &mut JobQueue,
    save: impl FnOnce(&JobQueue) -> io::Result<()>,
) -> io::Result<()> {
    let mut command = String::new();
    // Здесь сервер читает строку из TCP-соединения. Ввод с клавиатуры находится
    // в Messenger: src/bin/messenger_db.rs -> src/queue_client.rs.
    BufReader::new(stream.try_clone()?).read_line(&mut command)?;

    // Обработчик меняет очередь, затем сервер сохраняет её и отвечает клиенту.
    let response = process_command(command.trim(), queue);
    save(queue)?;
    writeln!(stream, "{response}")?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::{BufRead, BufReader, Write},
        net::TcpStream,
        thread,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn tcp_client_receives_the_add_response() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
        let address = listener
            .local_addr()
            .expect("listener should have an address");

        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("test client should connect");
            let mut queue = JobQueue::new();
            handle_connection_with_save(stream, &mut queue, |_| Ok(()))
                .expect("server should handle the command");
        });

        let mut client = TcpStream::connect(address).expect("client should connect");
        writeln!(client, "ADD sent over TCP").expect("client should send a command");
        let mut response = String::new();
        BufReader::new(client)
            .read_line(&mut response)
            .expect("client should read the response");

        server.join().expect("test server thread should finish");
        assert_eq!(response.trim(), "OK 1");
    }

    #[test]
    fn messenger_job_is_processed_by_worker_and_confirmed() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
        let address = listener
            .local_addr()
            .expect("listener should have an address");
        let worker_address = address.to_string();
        let server = thread::spawn(move || {
            let mut queue = JobQueue::new();

            for _ in 0..3 {
                let (stream, _) = listener.accept().expect("test client should connect");
                handle_connection_with_save(stream, &mut queue, |_| Ok(()))
                    .expect("server should handle client command");
            }

            queue
        });

        let add_response = send_test_command(
            address,
            "ADD CHAT_MESSAGE|chat-1|sender-1|hello from messenger",
        );
        assert_eq!(add_response, "OK 1");

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        let log_file = std::env::temp_dir().join(format!(
            "job_queue_worker_test_{}_{}.txt",
            std::process::id(),
            unique
        ));
        assert!(
            crate::worker::process_one_job_at(&worker_address, &log_file)
                .expect("worker should process and confirm the job")
        );

        let mut queue = server.join().expect("test server thread should finish");
        assert_eq!(process_command("TAKE", &mut queue), "EMPTY");
        let log = fs::read_to_string(&log_file).expect("worker should write its log");
        let mut log_fields = log.trim_end().splitn(3, '|');
        assert!(
            log_fields
                .next()
                .and_then(|value| value.parse::<u64>().ok())
                .is_some()
        );
        assert_eq!(log_fields.next(), Some("1"));
        assert_eq!(
            log_fields.next(),
            Some("CHAT_MESSAGE|chat-1|sender-1|hello from messenger")
        );
        fs::remove_file(log_file).expect("temporary worker log should be removed");
    }

    fn send_test_command(address: std::net::SocketAddr, command: &str) -> String {
        let mut stream = TcpStream::connect(address).expect("messenger should connect");
        writeln!(stream, "{command}").expect("messenger should send command");
        let mut response = String::new();
        BufReader::new(stream)
            .read_line(&mut response)
            .expect("messenger should receive response");
        response.trim().to_string()
    }
}
