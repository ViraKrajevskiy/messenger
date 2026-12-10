use std::{collections::VecDeque, fs, io, time::{Duration, SystemTime, UNIX_EPOCH}, };
const JOB_TIMEOUT: Duration = Duration::from_secs(10);


#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Waiting,
    InProgress,
    Done,
    SetAside,
}

#[derive(Debug, Clone)]
pub struct Job {
    pub id: u32,
    pub status: JobStatus,
    pub attempts: u8,
    pub text: String,
    pub taken_at: Option<SystemTime>,
}

impl Job {
    pub fn new(id: u32, text: String) -> Self {
        Job {
            id,
            status: JobStatus::Waiting,
            attempts: 0,
            text,
            taken_at: None,
        }
    }
}


pub struct JobQueue {
    jobs: VecDeque<Job>,
    next_id:u32,
}

impl JobQueue {
    pub fn new() -> Self {
        JobQueue {
            jobs: VecDeque::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, text: String) -> u32 {
        let id = self.next_id;
        let job = Job::new(id, text);
        self.jobs.push_back(job);
        self.next_id += 1;
        id
    }

    fn requeue_expired(&mut self) {
        for job in &mut self.jobs {
            let expired = job.taken_at.is_some_and(|taken_at| {
                SystemTime::now()
                    .duration_since(taken_at)
                    .is_ok_and(|elapsed| elapsed >= JOB_TIMEOUT)
            });

            if expired {
                job.taken_at = None;

                if job.attempts >= 3 {
                    job.status = JobStatus::SetAside;
                } else {
                    job.status = JobStatus::Waiting;
                }
            }
        }
    }

    pub fn take(&mut self) -> Option<Job> {
        self.requeue_expired();
        let job = self.jobs
            .iter_mut()
            .find(|job| job.status == JobStatus::Waiting)?;

        job.status = JobStatus::InProgress;
        job.attempts += 1;
        job.taken_at = Some(SystemTime::now());

        Some(job.clone())
    }

    pub fn confirm(&mut self, id: u32) -> bool {
        let Some(job) = self.jobs
            .iter_mut()
            .find(|job| job.id == id && job.status == JobStatus::InProgress)
        else {
            return false;
        };

        job.status = JobStatus::Done;
        job.taken_at = None;
        true
    }


    pub fn save_to_file(&self) -> io::Result<()> {
        let mut contents = String::new();

        for job in &self.jobs {
            let status = match &job.status {
                JobStatus::Waiting => "Waiting",
                JobStatus::InProgress => "InProgress",
                JobStatus::Done => "Done",
                JobStatus::SetAside => "SetAside",
            };

            let taken_at = job.taken_at
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|time| time.as_secs().to_string())
                .unwrap_or_else(|| "-".to_string());

            contents.push_str(&format!(
                "{}|{}|{}|{}|{}\n",
                job.id, status, job.attempts, taken_at, job.text
            ));
        }

        fs::write("jobs.txt", contents)
    }


    pub fn load_from_file() -> io::Result<Self> {
        let contents = match fs::read_to_string("jobs.txt") {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::new());
            }
            Err(error) => return Err(error),
        };

        let invalid_row = || {
            io::Error::new(io::ErrorKind::InvalidData, "invalid row in jobs.txt")
        };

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_can_be_added_taken_and_confirmed() {
        let mut queue = JobQueue::new();

        let id = queue.add("test job".to_string());
        let job = queue.take().expect("queue should return a job");

        assert_eq!(job.id, id);
        assert_eq!(job.status, JobStatus::InProgress);
        assert_eq!(job.attempts, 1);

        assert!(queue.confirm(id));
        assert!(queue.take().is_none());
    }
}

#[test]
fn expired_job_returns_to_waiting() {
    let mut queue = JobQueue::new();
    queue.add("test".to_string());
    let _taken_job = queue.take().unwrap();

    let job = queue.jobs.front_mut().unwrap();
    job.taken_at = Some(SystemTime::now() - JOB_TIMEOUT - Duration::from_secs(1));

    queue.requeue_expired();

    assert_eq!(
        queue.jobs.front().unwrap().status,
        JobStatus::Waiting
    );
}

#[test]
fn expired_job_after_third_attempt_goes_to_set_aside() {
    let mut queue = JobQueue::new();
    queue.add("test".to_string());
    let _taken_job = queue.take().unwrap();

    let job = queue.jobs.front_mut().unwrap();
    job.attempts = 3;
    job.taken_at = Some(SystemTime::now() - JOB_TIMEOUT - Duration::from_secs(1));

    queue.requeue_expired();

    assert_eq!(
        queue.jobs.front().unwrap().status,
        JobStatus::SetAside
    );
}