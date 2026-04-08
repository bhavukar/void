use std::process::Command;

#[cfg(target_os = "macos")]
pub fn open_intellij_project(path: &str) {
    println!("Opening IntelliJ: {}", path);
    let script = format!("tell application \"IntelliJ IDEA\" to open \"{}\"", path);
    execute_applescript(&script);
}

#[cfg(target_os = "windows")]
pub fn open_intellij_project(path: &str) {
    println!("Opening IntelliJ: {}", path);
    let _ = Command::new("cmd")
        .args(&["/C", "start", "idea64", path])
        .output();
}

#[cfg(target_os = "macos")]
pub fn run_terminal_command(cmd: &str) {
    println!("Executing Shell: {}", cmd);
    let script = format!("tell application \"Terminal\" to do script \"{}\"", cmd);
    execute_applescript(&script);
}

#[cfg(target_os = "windows")]
pub fn run_terminal_command(cmd: &str) {
    println!("Executing Shell: {}", cmd);
    let _ = Command::new("cmd")
        .args(&["/C", "start", "cmd", "/K", cmd])
        .output();
}

#[cfg(target_os = "macos")]
pub fn launch_app(app_name: &str) {
    println!("Launching App: {}", app_name);
    let output = Command::new("open").arg("-a").arg(app_name).output();
    if let Err(e) = output {
        eprintln!("Failed to launch app {}: {}", app_name, e);
    }
}

#[cfg(target_os = "windows")]
pub fn launch_app(app_name: &str) {
    println!("Launching App: {}", app_name);
    let _ = Command::new("cmd")
        .args(&["/C", "start", app_name])
        .output();
}

#[cfg(target_os = "macos")]
fn execute_applescript(script: &str) {
    let output = Command::new("osascript").arg("-e").arg(script).output();
    if let Err(e) = output {
        eprintln!("Failed to execute AppleScript: {}", e);
    }
}
