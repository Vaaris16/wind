use crate::{command::Command, commands::utils::find_executable};

pub struct CustomCommand;

impl Command for CustomCommand {
    fn execute(&self, args: Vec<String>) {
        let exe_file = find_executable(&args[0]);

        match exe_file {
            Some(file) => {
                std::process::Command::new(&file)
                    .args(&args[1..])
                    .status()
                    .expect("failed to run command");
            }
            None => println!("{}: command not found", args[0]),
        }
    }
}
