use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};
use crate::worker::job_que::JobQueue;

pub fn main_server_function() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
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

pub fn handle_connection(mut stream: TcpStream, queue: &mut JobQueue) -> io::Result<()> {
    let mut command = String::new();
    BufReader::new(stream.try_clone()?).read_line(&mut command)?;

    let response = process_command(command.trim(), queue);
    queue.save_to_file()?;
    writeln!(stream, "{response}")?;

    Ok(())
}

pub fn process_command(command: &str, queue: &mut JobQueue) -> String {
    let (name, argument) = command.split_once(' ').unwrap_or((command, ""));

    match name {
        "ADD" if !argument.trim().is_empty() => {
            format!("OK {}", queue.add(argument.to_string()))
        }
        "TAKE" if argument.is_empty() => match queue.take() {
            Some(job) => format!("JOB {} {}", job.id, job.text),
            None => "EMPTY".to_string(),
        },
        "CONFIRM" => match argument.parse::<u32>() {
            Ok(id) if queue.confirm(id) => "OK".to_string(),
            Ok(_) => "ERR job not in progress".to_string(),
            Err(_) => "ERR invalid id".to_string(),
        },
        _ => "ERR unknown command".to_string(),
    }
}
