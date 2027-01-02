use std::{borrow::Cow, env, fs, path::Path};

use is_executable::is_executable;
use rustyline::{
    Helper,
    completion::{Completer, extract_word},
    highlight::Highlighter,
    hint::Hinter,
    validate::Validator,
};

use crate::BUILTIN_COMMANDS;

pub struct ShellHelper {
    pub commands: Vec<String>,
}

impl Default for ShellHelper {
    fn default() -> Self {
        Self {
            commands: ShellHelper::get_commands(),
        }
    }
}

impl ShellHelper {
    pub fn get_file_completions(dir: &str) -> Vec<String> {
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut file_names: Vec<String> = Vec::new();

        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let filename = if dir == Path::new(".") {
                name
            } else {
                format!("{}/{}", dir, name)
            };
            file_names.push(filename);
        }

        file_names
    }

    fn get_commands() -> Vec<String> {
        let mut builtin_commands: Vec<String> =
            BUILTIN_COMMANDS.iter().map(|s| s.to_string()).collect();
        let custom_command = ShellHelper::get_custom_commands();

        builtin_commands.extend(custom_command);

        builtin_commands.sort();
        builtin_commands.dedup();

        builtin_commands
    }

    fn get_custom_commands() -> Vec<String> {
        let mut commands: Vec<String> = Vec::new();
        let path_var = env::var("PATH").expect("failed to retrieve $PATH");
        let paths = path_var.split(":");

        for path in paths {
            let Ok(entries) = fs::read_dir(path) else {
                continue;
            };

            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && is_executable(&path)
                    && let Some(command) = path.file_name()
                {
                    commands.push(command.to_string_lossy().into_owned());
                }
            }
        }
        commands
    }
}

impl Completer for ShellHelper {
    type Candidate = String;
    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let (s, word) = extract_word(line, pos, None, |c| c == ' ');
        let dir = Path::new(&word)
            .parent()
            .filter(|p| p != &Path::new(""))
            .unwrap_or_else(|| Path::new("."));

        let mut autocomplete_words = ShellHelper::get_file_completions(&dir.to_string_lossy());
        autocomplete_words.extend(self.commands.clone());

        let candidate: Vec<String> = autocomplete_words
            .iter()
            .filter(|w| w.starts_with(word))
            .map(|w| {
                if Path::new(w).is_dir() {
                    format!("{w}/")
                } else {
                    format!("{w} ")
                }
            })
            .collect();

        if candidate.is_empty() {
            print!("\x07");
        }

        Ok((s, candidate))
    }
}

impl Hinter for ShellHelper {
    type Hint = String;
    fn hint(&self, _line: &str, _pos: usize, _ctx: &rustyline::Context<'_>) -> Option<Self::Hint> {
        None
    }
}

impl Highlighter for ShellHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> std::borrow::Cow<'l, str> {
        Cow::Borrowed(line)
    }

    fn highlight_char(
        &self,
        _line: &str,
        _pos: usize,
        _kind: rustyline::highlight::CmdKind,
    ) -> bool {
        false
    }
}

impl Validator for ShellHelper {}
impl Helper for ShellHelper {}
