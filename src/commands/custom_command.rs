use crate::command::Command;

pub struct CustomCommand;

impl Command for CustomCommand {
    fn execute(&self, args: &[&str]) {
        println!("{}: command not found", args[0]);
    }
}
