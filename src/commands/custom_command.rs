use crate::{
    command::Command,
    commands::utils::{get_executable, write_stdout},
};

pub struct CustomCommand;

impl Command for CustomCommand {
    fn execute(&self, args: &[String], stdout: &mut dyn std::io::prelude::Write) {
        match get_executable(&args[0]) {
            Some(path) => {
                let result = std::process::Command::new(path)
                    .args(args.iter().skip(1))
                    .output();
                match result {
                    Ok(ot) if ot.status.success() => {
                        write_stdout(stdout, &String::from_utf8_lossy(&ot.stdout))
                    }
                    Ok(ste) => {
                        let stderr = String::from_utf8_lossy(&ste.stderr);
                        eprintln!("{}: error: {}", ste.status, stderr)
                    }
                    Err(e) => eprintln!("{}: failed to execute command", e),
                }
            }
            None => eprintln!("{}: command not found", args[0]),
        };
    }
}
