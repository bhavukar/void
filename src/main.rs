mod audio;
mod executor;
mod intent;
mod stt;

use anyhow::Result;
use std::sync::Arc;
use tokio::time::{self, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    println!("Initializing VOID (Voice Orchestrated Integrated Daemon)...");

    // 1. Initialize STT Engine (Whisper)
    // Path to your ggml-base.en.bin in the models folder
    let model_path = "models/ggml-base.en.bin";
    let stt_engine = Arc::new(stt::SttEngine::new(model_path)?);

    // 2. Initialize Audio Engine
    let audio_engine = audio::AudioEngine::new()?;
    let (mut recorder, _stream) = audio_engine.start_recording()?;

    println!("VOID is listening. Use wake words 'Jarvis' or 'System'.");
    println!("Example: 'System, open IntelliJ'");

    // 3. Main processing loop
    let mut interval = time::interval(Duration::from_secs(3));
    loop {
        interval.tick().await;

        // Fetch the last 3 seconds of audio samples, resampled to 16kHz
        let samples = recorder.fetch_all_resampled();
        if samples.is_empty() {
            continue;
        }

        let stt_clone = Arc::clone(&stt_engine);
        
        // Transcribe in a blocking task to keep the loop responsive
        tokio::task::spawn_blocking(move || {
            match stt_clone.transcribe(&samples) {
                Ok(text) => {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        println!("Transcription: {}", trimmed);
                        intent::handle_command(trimmed);
                    }
                }
                Err(e) => eprintln!("Transcription error: {}", e),
            }
        });
    }
}
