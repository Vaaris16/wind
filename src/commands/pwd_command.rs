use std::env::current_dir;

use crate::{command::Command, commands::utils::write_stdout};

pub struct PwdCommand;

impl Command for PwdCommand {
    fn execute(&self, args: &[String], stdout: &mut dyn std::io::prelude::Write) {
        if args.len() > 1 {
            eprintln!("{}: too many arguments", args[0]);
        } else {
            let current_dir = current_dir().expect("failed to retrieve current directory");
            let pwd_output = format!("{}", current_dir.to_string_lossy());
            write_stdout(stdout, &pwd_output);
        }
    }
}
