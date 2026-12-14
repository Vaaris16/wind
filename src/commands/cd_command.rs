use std::env;

use crate::command::Command;

pub struct CdCommand;

impl Command for CdCommand {
    fn execute(&self, args: Vec<String>) {
        let home_dir = env::home_dir().expect("failed to retrieve $HOME");

        match args.get(1) {
            None => {
                env::set_current_dir(&home_dir).expect("failed to set current directory to $HOME")
            }
            Some(path) => match *&path.as_str() {
                "~" => env::set_current_dir(&home_dir)
                    .expect("failed to set current directory to $HOME"),
                _ => env::set_current_dir(&path).expect("failed to change directory"),
            },
        }
    }
}
