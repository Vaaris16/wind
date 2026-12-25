use crate::command::Command;

pub struct ExitCommand;

impl Command for ExitCommand {
    fn execute(
        &self,
        _args: &[String],
        _stdout: &mut dyn std::io::prelude::Write,
        _stderr: &mut dyn std::io::prelude::Write,
    ) {
        std::process::exit(0);
    }
}
