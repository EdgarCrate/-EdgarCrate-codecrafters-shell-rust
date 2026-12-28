use std::path::{Path, PathBuf};
use std::{env, process};

pub fn read_path() -> Result<String, env::VarError> {
    env::var("PATH")
}

pub fn is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = path.metadata() {
            return metadata.permissions().mode() & 0o111 != 0;
        }
        false
    }

    #[cfg(windows)]
    {
        let pathext =
            std::env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.BAT;.CMD;.COM".to_string());
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let dot_ext = format!(".{}", ext).to_uppercase();
            return pathext
                .split(';')
                .any(|allowed| allowed.trim().eq_ignore_ascii_case(&dot_ext));
        }
        false
    }
}

pub fn run_external_program(program_path: &PathBuf, args: &Vec<String>) -> String {
    let output = process::Command::new(program_path)
        .args(args)
        .output()
        .expect("Error getting output");
    let output = output.stdout;
    String::from_utf8(output).expect("error while converting")
}
