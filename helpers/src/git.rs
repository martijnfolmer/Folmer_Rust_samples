//! Git utilities for pulling changes and automatically committing and pushing local edits.

use std::path::Path;
use std::process::Command;

/// Pulls changes from the configured remote repository in folder.
///
/// Runs git pull with folder as the working directory and prints standard
/// output on success.
///
/// # Arguments
///
/// * folder - Path to the local Git repository.
///
/// # Errors
///
/// Returns an error if git cannot be spawned or if git pull exits with a
/// non-zero status (including stderr in the message).
pub fn git_pull<P: AsRef<Path>>(folder: P) -> Result<(), String> {
    let output = Command::new("git")
        .arg("pull")
        .current_dir(folder)
        .output()
        .map_err(|e| format!("Failed to execute git: {e}"))?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        println!("{stdout}");
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("git pull failed: {stderr}"))
    }
}

/// Runs a git subcommand and arguments inside folder.
///
/// Returns the trimmed standard output on success.
///
/// # Arguments
///
/// * folder - Path to the local Git repository.
/// * args - Arguments passed to git (for example, &["status"] or &["push"]).
///
/// # Errors
///
/// Returns an error if git cannot be spawned or if the command exits with a
/// non-zero status, including both stdout and stderr.
pub fn run_git<P: AsRef<Path>>(folder: P, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(folder)
        .output()
        .map_err(|e| format!("Failed to execute git {:?}: {e}", args))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        Err(format!("git {:?} failed:\n{stdout}\n{stderr}", args))
    }
}

/// Stages all changes, commits them with a date-stamped message, and pushes to the remote.
///
/// Executes git add ., git commit -m "auto push YYYY-MM-DD", and git push
/// in folder, printing the push output on success. If there are no changes to
/// commit, the commit error is ignored so existing unpushed commits can still be
/// pushed (only use this if you are sure that committing all changes things does not break
/// anything)
///
/// # Arguments
///
/// * folder - Path to the local Git repository.
///
/// # Errors
///
/// Returns an error if staging or pushing fails, or if committing fails for a
/// reason other than "nothing to commit".
pub fn git_auto_push<P: AsRef<Path>>(folder: P) -> Result<(), String> {
    let folder = folder.as_ref();
    let message = format!("auto push {}", current_date_string());

    // Stage all changes
    run_git(folder, &["add", "."])?;

    // Commit
    if let Err(e) = run_git(folder, &["commit", "-m", &message]) {
        if !e.contains("nothing to commit") {
            return Err(e);
        }
    }

    // Push
    let push_output = run_git(folder, &["push"])?;
    println!("{push_output}");

    Ok(())
}

/// Returns the current local date formatted as YYYY-MM-DD.
pub fn current_date_string() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
