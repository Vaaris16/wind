use crate::{command::Command, commands::utils::write_stdout};

pub struct EchoCommand;

impl Command for EchoCommand {
    fn execute(
        &self,
        args: &[String],
        stdout: &mut dyn std::io::prelude::Write,
        _stderr: &mut dyn std::io::prelude::Write,
    ) {
        if args.len() == 1 {
            write_stdout(stdout, "\n");
        } else {
            let echo_output = format!("{}\n", args[1..].join(" "));
            write_stdout(stdout, &echo_output);
        }
    }
}
