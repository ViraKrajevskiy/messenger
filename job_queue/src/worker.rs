use std::{
    fs::OpenOptions,
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    path::Path,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const SERVER_ADDRESS: &str = "127.0.0.1:5757";
const LOG_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/processed_jobs.txt");

// Worker не читает команды с клавиатуры: он сам отправляет TAKE и CONFIRM серверу.
pub fn run_worker() {
    println!("Worker запущен. Ожидаю задания от сервера...");

    loop {
        match process_one_job_at(SERVER_ADDRESS, Path::new(LOG_FILE)) {
            Ok(true) => {}
            Ok(false) => thread::sleep(Duration::from_secs(1)),
            Err(error) => {
                eprintln!("Ошибка Worker: {error}");
                thread::sleep(Duration::from_secs(1));
            }
        }
    }
}

pub fn process_one_job_at(server_address: &str, log_file: &Path) -> io::Result<bool> {
    let response = send_command(server_address, "TAKE")?;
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
        .open(log_file)?;
    let processed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?
        .as_secs();
    writeln!(log, "{processed_at}|{id}|{job_text}")?;

    let confirmation = send_command(server_address, &format!("CONFIRM {id}"))?;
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

fn send_command(server_address: &str, command: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(server_address)?;
    writeln!(stream, "{command}")?;

    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;
    Ok(response)
}
