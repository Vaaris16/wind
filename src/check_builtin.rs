use crate::BUILTIN_COMMANDS;

pub fn check_builtin(arg: &str) -> bool {
    let mut is_builtin = false;
    if BUILTIN_COMMANDS.contains(&arg) {
        is_builtin = true
    }

    is_builtin
}
