use std::io::{self, Write, stdout};

use crate::{command::command_factory, lexer::get_command_args};

mod check_builtin;
mod command;
mod commands;
mod lexer;

pub const BUILTIN_COMMANDS: [&str; 5] = ["type", "exit", "echo", "pwd", "cd"];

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

        let command_args: Vec<String> = get_command_args(&command);

        command_factory(&command_args[0]).execute(&command_args);
        io::stdout().flush().unwrap();
    }
}
