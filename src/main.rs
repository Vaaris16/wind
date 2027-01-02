use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};

use is_executable::is_executable;
use rustyline::{Editor, config::Configurer, history::DefaultHistory};

use crate::{
    command::command_factory,
    lexer::get_command_args,
    redirect_standard_streams::{get_stderr, get_stdout},
    shell_helper::ShellHelper,
};

mod check_builtin;
mod command;
mod commands;
mod lexer;
mod redirect_standard_streams;
mod shell_helper;

pub const BUILTIN_COMMANDS: [&str; 5] = ["type", "exit", "echo", "pwd", "cd"];

fn main() {
    let commands = get_commands();
    let auto_complete = ShellHelper { words: commands };
    let mut rl = Editor::<ShellHelper, DefaultHistory>::new().unwrap();

    rl.set_helper(Some(auto_complete));
    rl.set_completion_type(rustyline::CompletionType::List);

    loop {
        let command = rl.readline("$ ").unwrap();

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

pub fn get_file_completions(dir: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut file_names: Vec<String> = Vec::new();

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let filename = if dir == Path::new(".") {
            name
        } else {
            format!("{}/{}", dir, name)
        };
        file_names.push(filename);
    }

    file_names
}

fn get_commands() -> Vec<String> {
    let mut builtin_commands: Vec<String> =
        BUILTIN_COMMANDS.iter().map(|s| s.to_string()).collect();
    let custom_command = get_custom_commands();

    builtin_commands.extend(custom_command);

    builtin_commands.sort();
    builtin_commands.dedup();

    builtin_commands
}

fn get_custom_commands() -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    let path_var = env::var("PATH").expect("failed to retrieve $PATH");
    let paths = path_var.split(":");

    for path in paths {
        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_executable(&path) {
                if let Some(command) = path.file_name() {
                    commands.push(command.to_string_lossy().into_owned());
                }
            }
        }
    }
    commands
}
