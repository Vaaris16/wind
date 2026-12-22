use crate::commands::{
    custom_command::CustomCommand, echo_command::EchoCommand, exit_command::ExitCommand,
    type_command::TypeCommand,
};

pub trait Command {
    fn execute(&self, args: &[String]);
}

pub fn command_factory(command: &str) -> Box<dyn Command> {
    match command {
        "echo" => Box::new(EchoCommand),
        "exit" => Box::new(ExitCommand),
        "type" => Box::new(TypeCommand),
        _ => Box::new(CustomCommand),
    }
}
