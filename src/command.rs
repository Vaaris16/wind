use std::io::Write;

use crate::commands::{
    cd_command::CdCommand, custom_command::CustomCommand, echo_command::EchoCommand,
    exit_command::ExitCommand, pwd_command::PwdCommand, type_command::TypeCommand,
};

pub trait Command {
    fn execute(&self, args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write);
}

pub fn command_factory(command: &str) -> Box<dyn Command> {
    match command {
        "echo" => Box::new(EchoCommand),
        "exit" => Box::new(ExitCommand),
        "type" => Box::new(TypeCommand),
        "pwd" => Box::new(PwdCommand),
        "cd" => Box::new(CdCommand),
        _ => Box::new(CustomCommand),
    }
}
