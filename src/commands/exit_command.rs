use crate::command::Command;

pub struct ExitCommand;

impl Command for ExitCommand {
    fn execute(&self, args: Vec<String>) {
        std::process::exit(0);
    }
}
