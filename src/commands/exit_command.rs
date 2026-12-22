use crate::command::Command;

pub struct ExitCommand;

impl Command for ExitCommand {
    fn execute(&self, args: &[&str]) {
        std::process::exit(0);
    }
}
