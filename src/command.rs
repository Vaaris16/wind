use crate::commands::{custom_command::CustomCommand, exit_command::ExitCommand};

pub trait Command {
    fn execute(&self, args: &[&str]);
}

pub fn match_command(name: &str) -> Box<dyn Command> {
    match name {
        "exit" => Box::new(ExitCommand),
        _ => Box::new(CustomCommand),
    }
}
