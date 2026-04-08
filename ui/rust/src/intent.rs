use crate::executor;

pub fn handle_command(text: &str) {
    let lower_text = text.to_lowercase();
    
    // Check for wake word with common misinterpretations
    let wake_words = ["jarvis", "system", "age average", "john race", "service", "travis"];
    let has_wake_word = wake_words.iter().any(|&w| lower_text.contains(w));

    if !has_wake_word {
        return;
    }

    println!("Wake word detected! Analyzing command: '{}'", text);

    if lower_text.contains("open arc") || lower_text.contains("open arch") {
        executor::launch_app("Arc");
    } else if lower_text.contains("open terminal") {
        executor::launch_app("Terminal");
    } else if lower_text.contains("open intellij") || lower_text.contains("open intelligence") {
        executor::open_intellij_project("/Users/bhavukarora/IdeaProjects/void");
    } else if lower_text.contains("open work mode") || lower_text.contains("work mode") {
        println!("Activating Work Mode...");
        executor::launch_app("Arc");
        executor::launch_app("Terminal");
        executor::open_intellij_project("/Users/bhavukarora/IdeaProjects/void");
    } else if lower_text.contains("run server") {
        executor::run_terminal_command("ls -la"); 
    } else {
        println!("Wake word detected, but command not recognized: '{}'", text);
    }
}
