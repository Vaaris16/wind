use std::{
    env,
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
