use std::mem::take;

enum LexerStates {
    None,
    SingleQuote,
    DoubleQuote,
}

pub fn get_command_args(command: &str) -> Vec<String> {
    let mut state = LexerStates::None;
    let mut current = String::new();
    let mut args = Vec::new();

    let mut chars = command.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\'' if matches!(state, LexerStates::None) => state = LexerStates::SingleQuote,
            '\'' if matches!(state, LexerStates::SingleQuote) => state = LexerStates::None,
            '\"' if matches!(state, LexerStates::None) => state = LexerStates::DoubleQuote,
            '\"' if matches!(state, LexerStates::DoubleQuote) => state = LexerStates::None,
            c if c.is_whitespace() && matches!(state, LexerStates::None) => {
                if !current.is_empty() {
                    chars.next();
                    args.push(take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }

    if !current.is_empty() {
        args.push(take(&mut current));
    };

    args
}
