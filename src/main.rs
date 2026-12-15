use std::{
    io::{self, Write},
    mem::take,
};

use crate::command::match_command;

mod command;
mod commands;

enum LexerState {
    None,
    SingleQuote,
    DoubleQuote,
}

fn lexer(input: &str) -> Vec<String> {
    let mut state = LexerState::None;
    let mut current = String::new();
    let mut args: Vec<String> = Vec::new();

    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\'' if matches!(state, LexerState::None) => state = LexerState::SingleQuote,
            '\'' if matches!(state, LexerState::SingleQuote) => state = LexerState::None,
            '\"' if matches!(state, LexerState::None) => state = LexerState::DoubleQuote,
            '\"' if matches!(state, LexerState::DoubleQuote) => state = LexerState::None,
            '\\' if !matches!(state, LexerState::SingleQuote) => {
                if let Some(next) = chars.peek() {
                    if matches!(state, LexerState::DoubleQuote) {
                        if matches!(next, '\"' | '\\') {
                            current.push(next.to_owned());
                        }
                    } else {
                        current.push(next.to_owned());
                    }
                }
            }
            c if c.is_whitespace() && matches!(state, LexerState::None) => {
                if !current.is_empty() {
                    args.push(take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }

    args
}

pub const SHELL_BUILTIN: [&str; 4] = ["exit", "echo", "type", "pwd"];
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let command_args: Vec<String> = lexer(&command);

        if command_args.is_empty() {
            continue;
        }

        match_command(&command_args[0]).execute(command_args);
    }
}
