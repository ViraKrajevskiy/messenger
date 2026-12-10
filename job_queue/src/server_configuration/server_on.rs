use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

use super::command_handler::process_command;
use crate::queue::JobQueue;

pub fn main_server_function() -> io::Result<()> {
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
    BufReader::new(stream.try_clone()?).read_line(&mut command)?;

    let response = process_command(command.trim(), queue);
    save(queue)?;
    writeln!(stream, "{response}")?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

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
}
