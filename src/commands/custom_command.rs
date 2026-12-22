use crate::command::Command;

pub struct CustomCommand;

impl Command for CustomCommand {
    fn execute(&self, args: &[String]) {
        println!("{}: command not found", args[0]);
    }
}
