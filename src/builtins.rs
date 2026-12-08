use crate::executable::{is_executable, read_path};
use std::env;

pub fn run_type(name: &str) -> Option<String> {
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
