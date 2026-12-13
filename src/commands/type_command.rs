use crate::{SHELL_BUILTIN, command::Command};

pub struct TypeCommand;

impl Command for TypeCommand {
    fn execute(&self, args: &[&str]) {
        for arg in &args[1..] {
            if SHELL_BUILTIN.contains(arg) {
                println!("{}: is a shell builtin", arg)
            } else {
                println!("{}: not found", arg)
            }
        }
    }
}
