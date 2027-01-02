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
    let auto_complete = ShellHelper::default();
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
