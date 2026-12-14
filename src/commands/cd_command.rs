use std::{env, path::Path};

use crate::command::Command;

pub struct CdCommand;

impl Command for CdCommand {
    fn execute(&self, args: &[&str]) {
        if args.len() > 1 {
            let path = Path::new(args[1]);
            if path.is_dir() {
                env::set_current_dir(path).expect("failed to change directory");
            } else {
                if path == Path::new("~") {
                    let home_dir = env::home_dir();
                    if let Some(home) = home_dir {
                        env::set_current_dir(home).expect("failed to set directory to $HOME");
                    }
                } else {
                    println!("{}: No such file or directory", args[0])
                }
            }
        }
    }
}
