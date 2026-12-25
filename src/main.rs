use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::Path,
};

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

        let mut command_args: Vec<String> = get_command_args(&command);

        let stdout: &mut dyn Write =
            &mut get_stdout(&mut command_args).expect("failed to set stdout");

        let stderr: &mut dyn Write =
            &mut get_stderr(&mut command_args).expect("failed to set stderr");

        command_factory(&command_args[0]).execute(&command_args, stdout, stderr);
        io::stdout().flush().unwrap();
    }
}

fn get_stdout(args: &mut Vec<String>) -> io::Result<Box<dyn Write>> {
    match args.iter().position(|arg| arg == ">" || arg == "1>") {
        Some(index) => {
            let Some(file_name) = args.get(index + 1).cloned() else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "wind: expected file name",
                ));
            };

            args.drain(index..=index + 1);
            Ok(Box::new(File::create(file_name)?))
        }
        None => Ok(Box::new(io::stdout())),
    }
}

fn get_stderr(args: &mut Vec<String>) -> io::Result<Box<dyn Write>> {
    match args.iter().position(|arg| arg == "2>") {
        Some(index) => {
            let Some(file_name) = args.get(index + 1).cloned() else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "wind: expected file name",
                ));
            };

            args.drain(index..=index + 1);
            Ok(Box::new(File::create(file_name)?))
        }
        None => Ok(Box::new(io::stderr())),
    }
}
