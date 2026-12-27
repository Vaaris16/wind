use std::{
    env,
    io::Write,
    path::{Path, PathBuf},
};

use is_executable::IsExecutable;

pub fn get_executable(exe_name: &str) -> Option<PathBuf> {
    let path_env = env::var("PATH").expect("failed to retieve $PATH");
    let paths = path_env.split(":");

    for path in paths {
        let exe_path = Path::new(&path).join(exe_name);
        if exe_path.is_executable() {
            return Some(exe_path);
        }
    }

    None
}

pub fn write_stderr(stderr: &mut dyn Write, output: &str) {
    stderr.write_all(output.as_bytes()).unwrap();
}

pub fn write_stdout(stdout: &mut dyn Write, output: &str) {
    if let Err(e) = stdout.write_all(output.as_bytes()) {
        eprintln!("{}: failed to write output", e);
    }
}
