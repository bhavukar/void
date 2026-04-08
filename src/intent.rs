use crate::executor;

pub fn handle_command(text: &str) {
    let lower_text = text.to_lowercase();
    
    // Check for wake word
    if !lower_text.contains("jarvis") && !lower_text.contains("system") {
        return;
    }

    println!("Wake word detected! Analyzing command: {}", text);

    if lower_text.contains("open intellij") {
        // Example path, could be dynamic
        executor::open_intellij_project("/Users/bhavukarora/IdeaProjects");
    } else if lower_text.contains("run server") {
        executor::run_terminal_command("ls -la"); // Placeholder
    } else if lower_text.contains("chrome") {
        executor::launch_app("Google Chrome");
    } else if lower_text.contains("terminal") {
        executor::launch_app("Terminal");
    }
}
