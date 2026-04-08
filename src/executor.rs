use std::process::Command;

pub fn open_intellij_project(path: &str) {
    println!("Opening IntelliJ: {}", path);
    let script = format!(
        "tell application \"IntelliJ IDEA\" to open \"{}\"",
        path
    );
    execute_applescript(&script);
}

pub fn run_terminal_command(cmd: &str) {
    println!("Executing Shell: {}", cmd);
    let script = format!(
        "tell application \"Terminal\" to do script \"{}\"",
        cmd
    );
    execute_applescript(&script);
}

fn execute_applescript(script: &str) {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output();

    if let Err(e) = output {
        eprintln!("Failed to execute AppleScript: {}", e);
    }
}

pub fn launch_app(app_name: &str) {
    let script = format!("tell application \"{}\" to activate", app_name);
    execute_applescript(&script);
}
