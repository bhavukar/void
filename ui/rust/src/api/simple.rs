use crate::{audio, intent, stt};
use std::sync::Arc;
use tokio::time::{self, Duration};

#[flutter_rust_bridge::frb(sync)]
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

#[flutter_rust_bridge::frb(sync)]
pub fn start_daemon() -> anyhow::Result<()> {
    std::thread::spawn(|| {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            println!("Initializing VOID Daemon in background...");

            // NOTE: Path might need Adjustment for cross-platform app deployment
            let model_path = "models/ggml-base.en.bin"; 
            let stt_engine = match stt::SttEngine::new(model_path) {
                Ok(engine) => Arc::new(engine),
                Err(e) => {
                    eprintln!("Failed to load STT Engine: {}", e);
                    return;
                }
            };

            let audio_engine = match audio::AudioEngine::new() {
                Ok(engine) => engine,
                Err(e) => {
                    eprintln!("Failed to load Audio Engine: {}", e);
                    return;
                }
            };
            
            let (mut recorder, _stream) = match audio_engine.start_recording() {
                Ok(res) => res,
                Err(e) => {
                    eprintln!("Failed to start recording: {}", e);
                    return;
                }
            };

            println!("VOID daemon running cross-platform. Listening...");
            
            let mut interval = time::interval(Duration::from_secs(3));
            loop {
                interval.tick().await;

                let samples = recorder.fetch_all_resampled();
                if samples.is_empty() {
                    continue;
                }

                let stt_clone = Arc::clone(&stt_engine);
                tokio::task::spawn_blocking(move || {
                    if let Ok(text) = stt_clone.transcribe(&samples) {
                        let trimmed = text.trim();
                        if !trimmed.is_empty() {
                            println!("Transcription: {}", trimmed);
                            intent::handle_command(trimmed);
                        }
                    }
                });
            }
        });
    });

    Ok(())
}
