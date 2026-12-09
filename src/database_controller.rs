use std::fs;
use std::process;
use std::path::Path;
use std::env;

fn database_check() {
    let mut is_present:bool=true;
    is_present = Path::new("messenger.db").exists();
    let path = env::current_dir(); println!("The current directory is {}", path.expect("REASON").display());
    if is_present == false { println!("File not found"); } else { println!("File Found") }
}