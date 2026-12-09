use std::time::Instant;
use std::collections::VecDeque;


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
    pub taken_at: Option<Instant>,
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
}