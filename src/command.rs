use crate::commands::{
    custom_command::CustomCommand, echo_command::EchoCommand, exit_command::ExitCommand,
};

pub trait Command {
    fn execute(&self, args: &[&str]);
}

pub fn match_command(name: &str) -> Box<dyn Command> {
    match name {
        "exit" => Box::new(ExitCommand),
        "echo" => Box::new(EchoCommand),
        _ => Box::new(CustomCommand),
    }
}
