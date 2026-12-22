use crate::commands::{
    custom_command::CustomCommand, echo_command::EchoCommand, exit_command::ExitCommand,
    pwd_command::PwdCommand, type_command::TypeCommand,
};

pub trait Command {
    fn execute(&self, args: &[String]);
}

pub fn command_factory(command: &str) -> Box<dyn Command> {
    match command {
        "echo" => Box::new(EchoCommand),
        "exit" => Box::new(ExitCommand),
        "type" => Box::new(TypeCommand),
        "pwd" => Box::new(PwdCommand),
        _ => Box::new(CustomCommand),
    }
}
