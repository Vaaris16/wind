use std::env::{self};

use crate::command::Command;

pub struct PwdCommand;

impl Command for PwdCommand {
    fn execute(&self, args: Vec<String>) {
        if args.len() > 1 {
            println!("{}: too many arguments", args[0]);
        } else {
            let current_dir = env::current_dir()
                .expect("failed to retrieve current directory")
                .to_string_lossy()
                .to_string();
            println!("{}", current_dir);
        }
    }
}
