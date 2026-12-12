use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use uuid::Uuid;

const QUEUE_SERVER_ADDRESS: &str = "127.0.0.1:5757";

// TCP-клиент на стороне Messenger. Текст сообщения вводится в open_chat,
// а ручные команды — в queue_command_menu (оба находятся в messenger_db.rs).
pub fn enqueue_chat_message(chat_id: Uuid, sender_id: Uuid, text: &str) -> io::Result<u32> {
    enqueue_chat_message_at(QUEUE_SERVER_ADDRESS, chat_id, sender_id, text)
}

/// Sends one text command to the queue server and returns its one-line response.
pub fn send_queue_command(command: &str) -> io::Result<String> {
    send_queue_command_at(QUEUE_SERVER_ADDRESS, command)
}

fn enqueue_chat_message_at(
    server_address: &str,
    chat_id: Uuid,
    sender_id: Uuid,
    text: &str,
) -> io::Result<u32> {
    let safe_text = text.replace(['\r', '\n'], " ");
    let command = format!("ADD CHAT_MESSAGE|{chat_id}|{sender_id}|{safe_text}");

    let response = send_queue_command_at(server_address, &command)?;

    let job_id = response
        .trim()
        .strip_prefix("OK ")
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, response.trim().to_owned()))?;

    Ok(job_id)
}

fn send_queue_command_at(server_address: &str, command: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(server_address)?;
    writeln!(stream, "{}", command.replace(['\r', '\n'], " "))?;

    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;
    Ok(response.trim_end().to_owned())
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

    #[test]
    fn manual_command_is_sent_and_server_reply_is_returned() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
        let address = listener
            .local_addr()
            .expect("listener should have an address")
            .to_string();

        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("messenger should connect");
            let mut command = String::new();
            BufReader::new(stream.try_clone().expect("stream should clone"))
                .read_line(&mut command)
                .expect("server should read command");
            assert_eq!(command.trim(), "ADD manual-check");
            writeln!(stream, "OK 42").expect("server should reply");
        });

        let response = send_queue_command_at(&address, "ADD manual-check")
            .expect("messenger should receive the queue response");
        server.join().expect("test server thread should finish");
        assert_eq!(response, "OK 42");
    }
}
