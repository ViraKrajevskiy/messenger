use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use uuid::Uuid;

const QUEUE_SERVER_ADDRESS: &str = "127.0.0.1:7878";

pub fn enqueue_chat_message(chat_id: Uuid, sender_id: Uuid, text: &str) -> io::Result<u32> {
    let safe_text = text.replace(['\r', '\n'], " ");
    let command = format!("ADD CHAT_MESSAGE|{chat_id}|{sender_id}|{safe_text}");

    let mut stream = TcpStream::connect(QUEUE_SERVER_ADDRESS)?;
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
