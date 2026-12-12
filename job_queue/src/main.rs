fn main() -> std::io::Result<()> {
    // Этот бинарник запускает только TCP-сервер очереди; команды из терминала
    // вводятся в Messenger и приходят сюда по сети.
    job_queue::server_configuration::main_server_function()
}
