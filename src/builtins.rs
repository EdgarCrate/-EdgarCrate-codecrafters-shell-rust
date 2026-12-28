use crate::executable::{is_executable, read_path};
use std::{env, path::PathBuf};

/// given an executable name, try to find the existece of it and check if it is executable.
pub fn find_executable_in_path(name: &str) -> Option<PathBuf> {
    let paths = read_path().unwrap();
    let list_of_paths = env::split_paths(&paths);

    let openable = list_of_paths
        .into_iter()
        .map(|dir| dir.join(name))
        .find(|p| is_executable(p));

    openable
}

pub fn run_type(name: &str) -> Option<String> {
    let openable = find_executable_in_path(name);
    if let Some(item) = openable {
        return Some(item.display().to_string());
    }
    None
}
