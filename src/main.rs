use std::io::{self, Write};

use crate::command::match_command;

mod command;
mod commands;

pub const SHELL_BUILTIN: [&str; 4] = ["exit", "echo", "type", "pwd"];

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let command_args: Vec<&str> = command.split_whitespace().collect();

        if command_args.is_empty() {
            continue;
        }

        match_command(command_args[0]).execute(&command_args);
    }
}
