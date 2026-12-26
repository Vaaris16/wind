use std::{env::current_dir, fmt::format};

use crate::{
    command::Command,
    commands::utils::{write_stderr, write_stdout},
};

pub struct PwdCommand;

impl Command for PwdCommand {
    fn execute(
        &self,
        args: &[String],
        stdout: &mut dyn std::io::prelude::Write,
        stderr: &mut dyn std::io::prelude::Write,
    ) {
        if args.len() > 1 {
            let too_many_args = format!("{}: too many arguments\n", args[0]);
            write_stderr(stderr, &too_many_args);
        } else {
            let current_dir = match current_dir() {
                Ok(dir) => dir,
                Err(e) => {
                    let err_dir = format!("{}: failed to retrieve current directory\n", e);
                    write_stderr(stderr, &err_dir);
                    return;
                }
            };

            let pwd_output = format!("{}\n", current_dir.to_string_lossy());
            write_stdout(stdout, &pwd_output);
        }
    }
}
