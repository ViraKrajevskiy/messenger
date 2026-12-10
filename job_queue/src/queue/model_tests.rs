use super::*;
use std::time::UNIX_EPOCH;
use std::{fs, path::PathBuf};

fn temporary_state_file(test_name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "job_queue_{test_name}_{}_{}.txt",
        std::process::id(),
        unique
    ))
}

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

#[test]
fn expired_job_returns_to_waiting() {
    let mut queue = JobQueue::new();
    queue.add("test".to_string());
    let _taken_job = queue.take().unwrap();

    let job = queue.jobs.front_mut().unwrap();
    job.taken_at = Some(SystemTime::now() - JOB_TIMEOUT - Duration::from_secs(1));

    queue.requeue_expired();

    assert_eq!(queue.jobs.front().unwrap().status, JobStatus::Waiting);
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

    assert_eq!(queue.jobs.front().unwrap().status, JobStatus::SetAside);
}

#[test]
fn expired_job_cannot_be_confirmed_late() {
    let mut queue = JobQueue::new();
    queue.add("test".to_string());
    let taken_job = queue.take().unwrap();

    let job = queue.jobs.front_mut().unwrap();
    job.taken_at = Some(SystemTime::now() - JOB_TIMEOUT - Duration::from_secs(1));

    assert!(!queue.confirm(taken_job.id));
    assert_eq!(queue.jobs.front().unwrap().status, JobStatus::Waiting);
}

#[test]
fn queue_state_survives_save_and_reload() {
    let path = temporary_state_file("round_trip");
    let mut queue = JobQueue::new();
    let id = queue.add("persist this job".to_string());
    queue.take().expect("job should be taken");
    queue.save_to_path(&path).expect("queue state should save");

    let mut restored = JobQueue::load_from_path(&path).expect("queue state should load");
    assert_eq!(restored.jobs[0].id, id);
    assert_eq!(restored.jobs[0].status, JobStatus::InProgress);
    assert_eq!(restored.jobs[0].attempts, 1);
    assert_eq!(restored.jobs[0].text, "persist this job");

    assert!(restored.confirm(id));
    restored
        .save_to_path(&path)
        .expect("confirmed state should save");
    let mut restored_again = JobQueue::load_from_path(&path).expect("confirmed state should load");
    assert_eq!(restored_again.jobs[0].status, JobStatus::Done);
    assert_eq!(restored_again.add("next job".to_string()), id + 1);

    fs::remove_file(path).expect("temporary state file should be removed");
}

#[test]
fn expired_job_is_retried_after_reload() {
    let path = temporary_state_file("timeout_reload");
    let mut queue = JobQueue::new();
    queue.add("retry after restart".to_string());
    queue.take().expect("job should be taken");
    queue.jobs[0].taken_at = Some(SystemTime::now() - JOB_TIMEOUT - Duration::from_secs(2));
    queue
        .save_to_path(&path)
        .expect("expired state should save");

    let mut restored = JobQueue::load_from_path(&path).expect("expired state should load");
    let retried = restored
        .take()
        .expect("expired job should become available again");
    assert_eq!(retried.status, JobStatus::InProgress);
    assert_eq!(retried.attempts, 2);

    fs::remove_file(path).expect("temporary state file should be removed");
}
