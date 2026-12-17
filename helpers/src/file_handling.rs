#[allow(dead_code)]
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
/// Check if a file or path exists
pub fn file_exists(fname : &str) -> bool {
    Path::new(fname).exists()
}


#[allow(dead_code)]
/// Get all files in a directory
pub fn list_files(dir: &str) -> io::Result<Vec<PathBuf>> {

    let path : &Path = Path::new(dir);
    let mut entries = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        entries.push(entry.path());
    }
    Ok(entries)
}

#[allow(dead_code)]
/// Get all files in a directory and all of its subdirectories
pub fn list_files_recursive(dir: &str) -> io::Result<Vec<PathBuf>> {

    let path : &Path = Path::new(dir);
    let mut results = Vec::new();
    let mut stack = vec![path.to_path_buf()];

    while let Some(current_dir) = stack.pop() {
        for entry in fs::read_dir(current_dir)? {
            let entry = entry?;
            let path = entry.path();

            // file_type() does not follow symlinks, preventing infinite symlink loops
            if entry.file_type()?.is_dir() {
                stack.push(path.clone());
            }
            results.push(path);
        }
    }

    Ok(results)
}

#[allow(dead_code)]
/// Find all files of a certain type in a directory (non-recursive)
pub fn find_files_by_ext(dir: &str, ext: &str) -> io::Result<Vec<PathBuf>> {

    let path : &Path = Path::new(dir);
    let mut matching_files = Vec::new();
    let target_ext = OsStr::new(ext);

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();

        if entry.file_type()?.is_file() && path.extension() == Some(target_ext) {
            matching_files.push(path);
        }
    }

    Ok(matching_files)
}

#[allow(dead_code)]
/// Find all files of a certain type recursively
pub fn find_files_by_ext_recursive(dir: &str, ext: &str) -> io::Result<Vec<PathBuf>> {
    let path : &Path = Path::new(dir);
    let mut matching_files = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    let target_ext = OsStr::new(ext);

    while let Some(current_dir) = stack.pop() {
        for entry in fs::read_dir(current_dir)? {
            let entry = entry?;
            let path = entry.path();
            let file_type = entry.file_type()?;

            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file() && path.extension() == Some(target_ext) {
                matching_files.push(path);
            }
        }
    }

    Ok(matching_files)
}