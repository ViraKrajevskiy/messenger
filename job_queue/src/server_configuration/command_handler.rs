use crate::queue::JobQueue;

// Получает уже прочитанную сервером TCP-команду; stdin здесь не используется.
pub(super) fn process_command(command: &str, queue: &mut JobQueue) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_commands_add_take_and_confirm_a_job() {
        let mut queue = JobQueue::new();

        assert_eq!(process_command("ADD hello", &mut queue), "OK 1");
        assert_eq!(process_command("TAKE", &mut queue), "JOB 1 hello");
        assert_eq!(process_command("CONFIRM 1", &mut queue), "OK");
        assert_eq!(process_command("TAKE", &mut queue), "EMPTY");
    }

    #[test]
    fn invalid_commands_return_errors() {
        let mut queue = JobQueue::new();

        assert_eq!(process_command("ADD", &mut queue), "ERR unknown command");
        assert_eq!(
            process_command("TAKE extra", &mut queue),
            "ERR unknown command"
        );
        assert_eq!(
            process_command("CONFIRM nope", &mut queue),
            "ERR invalid id"
        );
        assert_eq!(
            process_command("CONFIRM 1", &mut queue),
            "ERR job not in progress"
        );
    }
}
