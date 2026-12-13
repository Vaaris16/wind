use std::{env, os::unix::fs::PermissionsExt, path::Path};

pub fn find_executable(command_name: &str) -> Option<String> {
    let path = env::var("PATH").expect("failed to read $PATH");
    let dirs: Vec<&str> = path.split(":").collect();
    for dir in dirs {
        let file_path = Path::new(dir).join(command_name);
        if file_path.is_file() {
            let metadata = std::fs::metadata(&file_path).expect("could not retrieve file metadata");
            if metadata.permissions().mode() & 0o111 != 0 {
                return Some(file_path.to_string_lossy().to_string());
            }
        }
    }

    return None;
}
