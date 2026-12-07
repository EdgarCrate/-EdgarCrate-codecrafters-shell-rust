use crate::SupportedCommands::UnsupportedCommand;
use std::io::{self, Write, stdin};
use std::path::{Path, PathBuf};

#[derive(PartialEq)]
enum SupportedCommands {
    Exit,
    Echo,
    Type,
    UnsupportedCommand,
}

impl SupportedCommands {
    fn from(c: &str) -> SupportedCommands {
        match c {
            "echo" => SupportedCommands::Echo,
            "exit" => SupportedCommands::Exit,
            "type" => SupportedCommands::Type,
            _ => SupportedCommands::UnsupportedCommand,
        }
    }
    fn is_builtin(command: SupportedCommands) -> bool {
        if command == UnsupportedCommand {
            return false;
        }
        return true;
    }
}

//If the command is not a builtin, your shell must go through every directory in PATH. For each directory:
//
// 1.- read the path
// 2.- get all path items separated into a list of strings
// 3.- try to open only the valid ones
// 4.- if the path exists open it, and check for files there
// 5.- in case that it does not exist go to the next item in the list
// 6.- if the file with the command name exists check if it has execution permissions
// 7.- if has execution permissions print <command> is <full_path> and stop
// 8.- if does not has execution permissions skip it and continue to the next dir (meaning it could be two "echos" in path but one not useful)
// 9.- if any executable matching is found then print <comand>: not found
use std::env;

fn read_path() -> Result<String, env::VarError> {
    env::var("PATH")
}

fn is_executable(path: &Path) -> bool {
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

fn type_functionality(name: &str) -> Option<String> {
    let paths = read_path().unwrap();
    let list_of_paths = env::split_paths(&paths);

    let openable = list_of_paths
        .into_iter()
        .map(|dir| dir.join(name))
        .find(|p| is_executable(p));

    if let Some(item) = openable {
        return Some(item.display().to_string());
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_my_path_var() {
        let value = read_path().unwrap();
        println!("{:?}", value)
    }

    #[test]
    fn read_path_components() {
        let value = read_path().unwrap();
        let list_of_paths = env::split_paths(&value);
        for path in list_of_paths {
            println!("{:?}", path);
        }
    }

    // #[test]
    // fn find_target_directory_if_valid() {
    //     // we read the path
    //     let file_name = "codecrafters-shell.exe";
    //     let target = PathBuf::from(
    //         "C:\\Users\\Toyin\\Desktop\\code_crafters\\codecrafters-shell-rust\\target\\debug\\codecrafters-shell.exe",
    //     );
    //     // let value = read_path().unwrap();
    //     let paths = env::split_paths(&target);
    //     // find the executable name in the paths and try open those.
    //     let openable = paths.into_iter().filter(|p| p.try_exists().is_ok());
    //     let mut openable = openable
    //         .into_iter()
    //         .filter(|p| p.is_file() && p.file_name() == Some(std::ffi::OsStr::new(file_name)));

    //     assert!(openable.next().is_some());
    // }

    // #[test]
    // fn target_file_has_execution_permissions() {
    //     // we read the path
    //     let file_name = "codecrafters-shell.exe";
    //     let target = PathBuf::from(
    //         "C:\\Users\\Toyin\\Desktop\\code_crafters\\codecrafters-shell-rust\\target\\debug\\codecrafters-shell.exe",
    //     );
    //     // let value = read_path().unwrap();
    //     let paths = env::split_paths(&target);
    //     // find the executable name in the paths and try open those.
    //     let openable = paths.into_iter().filter(|p| p.try_exists().is_ok());
    //     let mut openable = openable
    //         .into_iter()
    //         .filter(|p| p.is_file() && p.file_name() == Some(std::ffi::OsStr::new(file_name)));

    //     let item = openable.next().unwrap();

    //     let pathext = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
    //     if let Some(ext) = item.extension().and_then(|e| e.to_str()) {
    //         let dot_ext = format!(".{}", ext);
    //         let is_executable = pathext
    //             .split(';')
    //             .any(|allowed| allowed.eq_ignore_ascii_case(&dot_ext));
    //         assert!(is_executable)
    //     }
    // }
}

fn main() {
    loop {
        print!("$ ");
        // we flush the buffer after the print because if not, the next print will be in the same line
        io::stdout().flush().unwrap();
        let mut user_input = String::new();
        // when pressing enter the readline add "\n" to the string, thus we need to remove it
        stdin()
            .read_line(&mut user_input)
            .expect("An error ocurred while reading the input");

        let user_input = user_input.trim();
        let mut input_parts = user_input.split_whitespace();
        let command_string = input_parts.next();
        if let None = command_string {
            continue;
        }
        let command_value = command_string.expect("Command should have a value already");
        let command = SupportedCommands::from(command_value);
        let args: Vec<&str> = input_parts.collect();

        match command {
            SupportedCommands::UnsupportedCommand => {
                println!("{}: command not found", command_value)
            }
            SupportedCommands::Echo => {
                println!("{}", args.join(" "))
            }
            SupportedCommands::Type => {
                let command_argument = args.iter().next();
                if let Some(c) = command_argument {
                    let command_argument = SupportedCommands::from(c);
                    if SupportedCommands::is_builtin(command_argument) {
                        println!("{} is a shell builtin", c)
                    } else {
                        let path = type_functionality(&c);
                        if let Some(path) = path {
                            println!("{} is {}", c, path)
                        } else {
                            println!("{}: not found", c);
                        }
                    }
                }
            }
            SupportedCommands::Exit => break,
        }
    }
}
