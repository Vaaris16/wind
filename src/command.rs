use crate::commands::{
    cd_command::CdCommand, custom_command::CustomCommand, echo_command::EchoCommand,
    exit_command::ExitCommand, pwd_command::PwdCommand, type_command::TypeCommand,
};

pub trait Command {
    fn execute(&self, args: Vec<String>);
}

pub fn match_command(name: &str) -> Box<dyn Command> {
    match name {
        "exit" => Box::new(ExitCommand),
        "echo" => Box::new(EchoCommand),
        "type" => Box::new(TypeCommand),
        "pwd" => Box::new(PwdCommand),
        "cd" => Box::new(CdCommand),
        _ => Box::new(CustomCommand),
    }
}
