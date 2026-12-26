use crate::{
    command::Command,
    commands::utils::{get_executable, write_stderr, write_stdout},
};

pub struct CustomCommand;

impl Command for CustomCommand {
    fn execute(
        &self,
        args: &[String],
        stdout: &mut dyn std::io::prelude::Write,
        stderr: &mut dyn std::io::prelude::Write,
    ) {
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
                        let stde = String::from_utf8_lossy(&ste.stderr);
                        let stderr_output =
                            format!("{}({})\n", stde.trim_matches('\n'), ste.status);
                        write_stderr(stderr, &stderr_output);
                    }
                    Err(e) => {
                        let err = format!("{}: failed to execute command\n", e);
                        write_stderr(stderr, &err);
                    }
                }
            }
            None => {
                let not_found = format!("{}: command not found\n", args[0]);
                write_stderr(stderr, &not_found);
            }
        };
    }
}
