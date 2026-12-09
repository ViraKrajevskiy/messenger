use std::path::Path;
use std::env;
use rusqlite::{Connection, Result};

pub fn database_check() {
    let is_present = Path::new("messenger.db").is_file();
    let path = env::current_dir();
    println!("The current directory is {}", path.expect("Could not read the current directory").display());
    if !is_present {
        println!("File not found");
    } else {
        println!("File found");
    }
}


pub fn open_data_base() -> Result<Connection> {
    const PATH:&str = "./messenger.db";
    let db = Connection::open(PATH)?;
    Ok(db)
}
