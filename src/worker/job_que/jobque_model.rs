use std::time::Instant;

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