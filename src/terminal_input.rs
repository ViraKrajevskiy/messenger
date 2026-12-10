use std::io::{self, Write};

pub fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout()
        .flush()
        .expect("Не удалось вывести приглашение");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Не удалось прочитать ввод");

    input.trim().to_string()
}
