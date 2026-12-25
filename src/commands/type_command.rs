use crate::{
    check_builtin::check_builtin,
    command::Command,
    commands::utils::{get_executable, write_stdout},
};

pub struct TypeCommand;

impl Command for TypeCommand {
    fn execute(&self, args: &[String], stdout: &mut dyn std::io::prelude::Write) {
        if args.len() == 1 {
            write_stdout(stdout, "\n");
        } else {
            for arg in args.iter().skip(1) {
                match check_builtin(arg) {
                    true => {
                        let is_shell_builtin = format!("{}: is a shell builtin", arg);
                        write_stdout(stdout, &is_shell_builtin)
                    }
                    false => {
                        for arg in args.iter().skip(1) {
                            match get_executable(arg) {
                                Some(path) => {
                                    let custom_command =
                                        format!("{} is {}", arg, path.to_string_lossy());
                                    write_stdout(stdout, &custom_command)
                                }
                                None => eprintln!("{}: command not found", arg),
                            }
                        }
                    }
                }
            }
        }
    }
}
