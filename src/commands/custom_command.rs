use crate::{command::Command, commands::utils::get_executable};

pub struct CustomCommand;

impl Command for CustomCommand {
    fn execute(&self, args: &[String]) {
        match get_executable(&args[0]) {
            Some(path) => {
                if let Err(e) = std::process::Command::new(path)
                    .args(args.iter().skip(1))
                    .status()
                {
                    eprintln!("Error executing command: {e}");
                }
            }
            None => eprintln!("{}: command not found", args[0]),
        };
    }
}
