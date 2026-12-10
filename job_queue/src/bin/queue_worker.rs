use std::{
    fs::OpenOptions,
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    thread,
    time::Duration,
};

const SERVER_ADDRESS: &str = "127.0.0.1:5757";
const LOG_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/processed_jobs.txt");

fn main() {
    println!("Worker запущен. Ожидаю задания от сервера...");

    loop {
        match process_one_job() {
            Ok(true) => {}
            Ok(false) => thread::sleep(Duration::from_secs(1)),
            Err(error) => {
                eprintln!("Ошибка Worker: {error}");
                thread::sleep(Duration::from_secs(1));
            }
        }
    }
}

fn process_one_job() -> io::Result<bool> {
    let response = send_command("TAKE")?;
    let Some(job_data) = response.trim().strip_prefix("JOB ") else {
        if response.trim() == "EMPTY" {
            return Ok(false);
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("неожиданный ответ сервера: {}", response.trim()),
        ));
    };

    let (id_text, job_text) = job_data.split_once(' ').ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "сервер вернул задание без текста",
        )
    })?;
    let id = id_text
        .parse::<u32>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "сервер вернул неправильный ID"))?;

    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE)?;
    writeln!(log, "{id}|{job_text}")?;

    let confirmation = send_command(&format!("CONFIRM {id}"))?;
    if confirmation.trim() != "OK" {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!(
                "задание {id} записано в лог, но сервер не подтвердил его: {}",
                confirmation.trim()
            ),
        ));
    }

    println!("Задание {id} обработано и подтверждено.");
    Ok(true)
}

fn send_command(command: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(SERVER_ADDRESS)?;
    writeln!(stream, "{command}")?;

    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;
    Ok(response)
}
