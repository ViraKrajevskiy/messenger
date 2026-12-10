pub mod models;
pub mod worker;
mod database_controller;
mod server_configuration;
pub mod bin;

fn main() -> std::io::Result<()> {
    server_configuration::main_server_function()
}