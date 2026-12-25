use std::env::{home_dir, set_current_dir};

use crate::command::Command;

pub struct CdCommand;

impl Command for CdCommand {
    fn execute(&self, args: &[String], _stdout: &mut dyn std::io::prelude::Write) {
        if args.len() == 1 || args[0] == "~" {
            let home_dir = match home_dir() {
                Some(p) => p,
                None => {
                    eprintln!("failed to retrieve home dir");
                    return;
                }
            };

            match set_current_dir(home_dir) {
                Ok(_) => (),
                Err(e) => {
                    println!("{}: failed to change current dir", e);
                }
            };
        } else {
            match set_current_dir(&args[1]) {
                Ok(_) => (),
                Err(e) => {
                    println!("{}: failed to change current dir", e);
                }
            }
        }
    }
}
