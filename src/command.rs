use crate::commands::{
    custom_command::CustomCommand, echo_command::EchoCommand, exit_command::ExitCommand,
};

pub trait Command {
    fn execute(&self, args: &[&str]);
}

pub fn command_factory(command: &str) -> Box<dyn Command> {
    match command {
        "exit" => Box::new(ExitCommand),
        "echo" => Box::new(EchoCommand),
        _ => Box::new(CustomCommand),
    }
}
