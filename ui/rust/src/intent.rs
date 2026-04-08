use crate::executor;

pub fn handle_command(text: &str) {
    let lower_text = text.to_lowercase();
    
    // Check for wake word
    if !lower_text.contains("jarvis") && !lower_text.contains("system") {
        return;
    }

    println!("Wake word detected! Analyzing command: '{}'", text);

    if lower_text.contains("open arc") || lower_text.contains("open arch") {
        executor::launch_app("Arc");
    } else if lower_text.contains("open terminal") {
        executor::launch_app("Terminal");
    } else if lower_text.contains("open intellij") {
        executor::open_intellij_project("/Users/bhavukarora/IdeaProjects");
    } else if lower_text.contains("run server") {
        executor::run_terminal_command("ls -la"); 
    } else {
        println!("Wake word detected, but command not recognized: '{}'", text);
    }
}
