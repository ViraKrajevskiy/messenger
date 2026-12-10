mod worker;
mod server_configuration;

fn main() -> std::io::Result<()> {
    server_configuration::main_server_function()
}
