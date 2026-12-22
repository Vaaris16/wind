use crate::command::Command;

pub struct EchoCommand;

impl Command for EchoCommand {
    fn execute(&self, args: &[String]) {
        if args.len() == 1 {
            println!()
        } else {
            println!("{}", &args[1..].join(" "));
        }
    }
}
