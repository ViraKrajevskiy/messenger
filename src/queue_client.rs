use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use uuid::Uuid;

const QUEUE_SERVER_ADDRESS: &str = "127.0.0.1:5757";

pub fn enqueue_chat_message(chat_id: Uuid, sender_id: Uuid, text: &str) -> io::Result<u32> {
    enqueue_chat_message_at(QUEUE_SERVER_ADDRESS, chat_id, sender_id, text)
}

fn enqueue_chat_message_at(
    server_address: &str,
    chat_id: Uuid,
    sender_id: Uuid,
    text: &str,
) -> io::Result<u32> {
    let safe_text = text.replace(['\r', '\n'], " ");
    let command = format!("ADD CHAT_MESSAGE|{chat_id}|{sender_id}|{safe_text}");

    let mut stream = TcpStream::connect(server_address)?;
    writeln!(stream, "{command}")?;

    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;

    let job_id = response
        .trim()
        .strip_prefix("OK ")
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, response.trim().to_owned()))?;

    Ok(job_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    #[test]
    fn messenger_sends_chat_message_as_add_command() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
        let address = listener
            .local_addr()
            .expect("listener should have an address")
            .to_string();
        let chat_id = Uuid::from_u128(1);
        let sender_id = Uuid::from_u128(2);

        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("messenger should connect");
            let mut command = String::new();
            BufReader::new(stream.try_clone().expect("stream should clone"))
                .read_line(&mut command)
                .expect("server should read command");
            assert_eq!(
                command.trim(),
                format!("ADD CHAT_MESSAGE|{chat_id}|{sender_id}|hello world")
            );
            writeln!(stream, "OK 23").expect("server should reply with a job id");
        });

        let job_id = enqueue_chat_message_at(&address, chat_id, sender_id, "hello\nworld")
            .expect("messenger should receive the job id");
        server.join().expect("test server thread should finish");
        assert_eq!(job_id, 23);
    }
}
