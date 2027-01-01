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

#[allow(dead_code)]
/// Copy a single file from one location to another location
pub fn copy_file(src: &str, dst: &str) -> io::Result<()> {
    let dst_path = Path::new(dst);

    if let Some(parent) = dst_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    fs::copy(src, dst_path)?;
    Ok(())
}

#[allow(dead_code)]
/// copy a dir and all of its contents to another location, optionally deleting the target
/// dir first
pub fn copy_dir_all(src: &str, dst: &str, delete_dst: Option<bool>) -> io::Result<()> {
    let src_path = Path::new(src);
    let dst_path = Path::new(dst);

    // Delete the destination directory first if requested and it exists
    if delete_dst.unwrap_or(false) && dst_path.exists() {
        fs::remove_dir_all(dst_path)?;
    }

    // Ensure the destination directory exists
    fs::create_dir_all(dst_path)?;

    for entry in fs::read_dir(src_path)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let entry_src = entry.path();
        let entry_dst = dst_path.join(entry.file_name());

        if file_type.is_dir() {
            let next_src = entry_src.to_str().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Non-UTF-8 source path")
            })?;
            let next_dst = entry_dst.to_str().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Non-UTF-8 destination path")
            })?;
            // Pass Some(false) on recursive calls
            copy_dir_all(next_src, next_dst, Some(false))?;
        } else {
            fs::copy(&entry_src, &entry_dst)?;
        }
    }

    Ok(())
}

#[allow(dead_code)]
/// Copy all files in a directory that has the extension (so all .py for example)
pub fn copy_files_of_type(src: &str, dst: &str, extensions: &[&str], delete_dst: Option<bool>, ) -> io::Result<()> {
    let src_path = Path::new(src);
    let dst_path = Path::new(dst);

    // Delete the destination directory first if requested and it exists
    if delete_dst.unwrap_or(false) && dst_path.exists() {
        fs::remove_dir_all(dst_path)?;
    }

    // Ensure the destination directory exists
    fs::create_dir_all(dst_path)?;

    for entry in fs::read_dir(src_path)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let entry_src = entry.path();
        let entry_dst = dst_path.join(entry.file_name());

        if file_type.is_dir() {
            let next_src = entry_src.to_str().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Non-UTF-8 source path")
            })?;
            let next_dst = entry_dst.to_str().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Non-UTF-8 destination path")
            })?;
            // Pass Some(false) on recursive calls
            copy_files_of_type(next_src, next_dst, extensions, Some(false))?;
        } else if let Some(ext) = entry_src.extension().and_then(|e| e.to_str()) {
            if extensions.contains(&ext) {
                fs::copy(&entry_src, &entry_dst)?;
            }
        }
    }

    Ok(())
}

#[allow(dead_code)]
/// Deleting file
pub fn delete_file(src: &str) -> io::Result<()> {
    fs::remove_file(src)?;
    Ok(())
}

#[allow(dead_code)]
/// Deleting directory, as well as its contents
pub fn delete_dir(src: &str) -> io::Result<()> {
    fs::remove_dir_all(src)?;
    Ok(())
}

#[allow(dead_code)]
/// Delete all files of a certain type inside a directory, optionally recursively so we look in all submaps as well
pub fn delete_files_of_type(src: &str, extensions: &[&str], recursive : bool) -> io::Result<()> {
    let mut all_files: Vec<PathBuf> = Vec::new();

    for extension in extensions {
        let mut files_for_ext = if recursive {
            find_files_by_ext_recursive(src, extension)?
        } else {
            find_files_by_ext(src, extension)?
        };
        all_files.append(&mut files_for_ext);
    }

    for file in all_files {
        fs::remove_file(file)?;
    }

    Ok(())
}
