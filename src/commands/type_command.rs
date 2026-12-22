use crate::{check_builtin::check_builtin, command::Command, commands::utils::get_executable};

pub struct TypeCommand;

impl Command for TypeCommand {
    fn execute(&self, args: &[String]) {
        if args.len() == 1 {
            println!();
        } else {
            for arg in args.iter().skip(1) {
                match check_builtin(arg) {
                    true => println!("{}: is a shell builtin", arg),
                    false => {
                        for arg in args.iter().skip(1) {
                            match get_executable(&arg) {
                                Some(path) => println!("{} is {}", arg, path.to_string_lossy()),
                                None => println!("{}: command not found", arg),
                            }
                        }
                    }
                }
            }
        }
    }
}
