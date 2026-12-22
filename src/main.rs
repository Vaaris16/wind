use std::io::{self, Write, stdout};

use crate::command::command_factory;

mod command;
mod commands;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin()
            .read_line(&mut command)
            .expect("wind: failed to read input");

        if command.trim().is_empty() {
            continue;
        }

        let command_args: Vec<&str> = command.split_whitespace().collect();

        command_factory(&command_args[0]).execute(&command_args);
    }
}
