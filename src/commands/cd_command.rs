use std::env::{home_dir, set_current_dir};

use crate::{command::Command, commands::utils::write_stderr};

pub struct CdCommand;

impl Command for CdCommand {
    fn execute(
        &self,
        args: &[String],
        _stdout: &mut dyn std::io::prelude::Write,
        stderr: &mut dyn std::io::prelude::Write,
    ) {
        if args.len() == 1 || args[0] == "~" {
            let home_dir = match home_dir() {
                Some(p) => p,
                None => {
                    eprintln!();
                    write_stderr(stderr, "failed to retrieve home dir");
                    return;
                }
            };

            match set_current_dir(home_dir) {
                Ok(_) => (),
                Err(e) => {
                    let err_change_dir = format!("{}: failed to change current dir", e);
                    write_stderr(stderr, &err_change_dir);
                    println!();
                }
            };
        } else {
            match set_current_dir(&args[1]) {
                Ok(_) => (),
                Err(e) => {
                    let err_change_dir = format!("{}: failed to change current dir", e);
                    write_stderr(stderr, &err_change_dir);
                }
            }
        }
    }
}
