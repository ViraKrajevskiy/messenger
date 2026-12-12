use std::{
    fs, io,
    path::Path,
    time::{Duration, UNIX_EPOCH},
};

use super::model::{Job, JobQueue, JobStatus};

impl JobQueue {
    // Файловое сохранение состояния очереди; терминальный ввод обрабатывается сервером.
    pub fn save_to_file(&self) -> io::Result<()> {
        self.save_to_path(&jobs_file_path())
    }

    pub(super) fn save_to_path(&self, path: &Path) -> io::Result<()> {
        let mut contents = String::new();

        for job in &self.jobs {
            let status = match &job.status {
                JobStatus::Waiting => "Waiting",
                JobStatus::InProgress => "InProgress",
                JobStatus::Done => "Done",
                JobStatus::SetAside => "SetAside",
            };
            let taken_at = job
                .taken_at
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|time| time.as_secs().to_string())
                .unwrap_or_else(|| "-".to_string());

            contents.push_str(&format!(
                "{}|{}|{}|{}|{}\n",
                job.id, status, job.attempts, taken_at, job.text
            ));
        }

        fs::write(path, contents)
    }

    pub fn load_from_file() -> io::Result<Self> {
        Self::load_from_path(&jobs_file_path())
    }

    pub(super) fn load_from_path(path: &Path) -> io::Result<Self> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(error) => return Err(error),
        };

        let invalid_row = || io::Error::new(io::ErrorKind::InvalidData, "invalid row in jobs.txt");
        let mut queue = Self::new();

        for line in contents.lines() {
            let mut fields = line.splitn(5, '|');
            let id = fields
                .next()
                .and_then(|value| value.parse::<u32>().ok())
                .ok_or_else(invalid_row)?;
            let status = match fields.next() {
                Some("Waiting") => JobStatus::Waiting,
                Some("InProgress") => JobStatus::InProgress,
                Some("Done") => JobStatus::Done,
                Some("SetAside") => JobStatus::SetAside,
                _ => return Err(invalid_row()),
            };
            let attempts = fields
                .next()
                .and_then(|value| value.parse::<u8>().ok())
                .ok_or_else(invalid_row)?;
            let taken_at = match fields.next() {
                Some("-") => None,
                Some(value) => {
                    let seconds = value.parse::<u64>().map_err(|_| invalid_row())?;
                    let time = UNIX_EPOCH
                        .checked_add(Duration::from_secs(seconds))
                        .ok_or_else(invalid_row)?;
                    Some(time)
                }
                None => return Err(invalid_row()),
            };
            let text = fields.next().ok_or_else(invalid_row)?.to_string();

            queue.next_id = queue.next_id.max(id.saturating_add(1));
            queue.jobs.push_back(Job {
                id,
                status,
                attempts,
                text,
                taken_at,
            });
        }

        Ok(queue)
    }
}

fn jobs_file_path() -> std::path::PathBuf {
    // Файл лежит рядом с Cargo.toml отдельного проекта job_queue.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("jobs.txt")
}
