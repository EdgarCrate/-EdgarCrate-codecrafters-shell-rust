// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn read_my_path_var() {
//         let value = read_path().unwrap();
//         println!("{:?}", value)
//     }

//     #[test]
//     fn read_path_components() {
//         let value = read_path().unwrap();
//         let list_of_paths = env::split_paths(&value);
//         for path in list_of_paths {
//             println!("{:?}", path);
//         }
//     }

//     #[test]
//     fn find_target_directory_if_valid() {
//         // we read the path
//         let file_name = "codecrafters-shell.exe";
//         let target = PathBuf::from(
//             "C:\\Users\\Toyin\\Desktop\\code_crafters\\codecrafters-shell-rust\\target\\debug\\codecrafters-shell.exe",
//         );
//         // let value = read_path().unwrap();
//         let paths = env::split_paths(&target);
//         // find the executable name in the paths and try open those.
//         let openable = paths.into_iter().filter(|p| p.try_exists().is_ok());
//         let mut openable = openable
//             .into_iter()
//             .filter(|p| p.is_file() && p.file_name() == Some(std::ffi::OsStr::new(file_name)));

//         assert!(openable.next().is_some());
//     }

//     #[test]
//     fn target_file_has_execution_permissions() {
//         // we read the path
//         let file_name = "codecrafters-shell.exe";
//         let target = PathBuf::from(
//             "C:\\Users\\Toyin\\Desktop\\code_crafters\\codecrafters-shell-rust\\target\\debug\\codecrafters-shell.exe",
//         );
//         // let value = read_path().unwrap();
//         let paths = env::split_paths(&target);
//         // find the executable name in the paths and try open those.
//         let openable = paths.into_iter().filter(|p| p.try_exists().is_ok());
//         let mut openable = openable
//             .into_iter()
//             .filter(|p| p.is_file() && p.file_name() == Some(std::ffi::OsStr::new(file_name)));

//         let item = openable.next().unwrap();

//         let pathext = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
//         if let Some(ext) = item.extension().and_then(|e| e.to_str()) {
//             let dot_ext = format!(".{}", ext);
//             let is_executable = pathext
//                 .split(';')
//                 .any(|allowed| allowed.eq_ignore_ascii_case(&dot_ext));
//             assert!(is_executable)
//         }
//     }
// }
