use std::{
    collections::VecDeque,
    time::{Duration, SystemTime},
};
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
    // Очередь живёт в памяти сервера; текст команды приходит через аргументы методов.
    pub(super) jobs: VecDeque<Job>,
    pub(super) next_id: u32,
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
        let job = self
            .jobs
            .iter_mut()
            .find(|job| job.status == JobStatus::Waiting)?;

        job.status = JobStatus::InProgress;
        job.attempts += 1;
        job.taken_at = Some(SystemTime::now());

        Some(job.clone())
    }

    pub fn confirm(&mut self, id: u32) -> bool {
        self.requeue_expired();

        let Some(job) = self
            .jobs
            .iter_mut()
            .find(|job| job.id == id && job.status == JobStatus::InProgress)
        else {
            return false;
        };

        job.status = JobStatus::Done;
        job.taken_at = None;
        true
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
