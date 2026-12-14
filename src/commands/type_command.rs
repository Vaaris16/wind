use crate::{SHELL_BUILTIN, command::Command, commands::utils::find_executable};

pub struct TypeCommand;

impl Command for TypeCommand {
    fn execute(&self, args: Vec<String>) {
        for arg in &args[1..] {
            if SHELL_BUILTIN.contains(&arg.as_str()) {
                println!("{}: is a shell builtin", arg)
            } else {
                let exe_file = find_executable(arg);
                if let Some(exe_file_path) = exe_file {
                    println!("{} is {}", arg, exe_file_path);
                } else {
                    println!("{}: command not found", arg);
                }
            }
        }
    }
}
