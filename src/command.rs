use crate::commands::{custom_command::CustomCommand, exit_command::ExitCommand};

pub trait Command {
    fn execute(&self, args: &[&str]);
}

pub fn command_factory(command: &str) -> Box<dyn Command> {
    match command {
        "exit" => Box::new(ExitCommand),
        _ => Box::new(CustomCommand),
    }
}
