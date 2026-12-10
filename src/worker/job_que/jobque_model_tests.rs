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
