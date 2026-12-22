use std::env::current_dir;

use crate::command::Command;

pub struct PwdCommand;

impl Command for PwdCommand {
    fn execute(&self, args: &[String]) {
        if args.len() > 1 {
            println!("{}: too many arguments", args[0]);
        } else {
            let current_dir = current_dir().expect("failed to retrieve current directory");
            println!("{}", current_dir.to_string_lossy());
        }
    }
}
