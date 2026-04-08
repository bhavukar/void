use crate::{audio, intent, stt};
use crate::frb_generated::StreamSink;
use std::sync::Arc;
use tokio::time::{self, Duration};
use flutter_rust_bridge::frb;

#[frb(sync)]
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

pub fn start_daemon(sink: StreamSink<String>) -> anyhow::Result<()> {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            println!("Initializing VOID Daemon in background...");
            println!("Current working directory: {:?}", std::env::current_dir().unwrap_or_default());

            // Try multiple paths to find the model file
            let model_paths = [
                "models/ggml-base.en.bin",
                "ui/models/ggml-base.en.bin",
                "../models/ggml-base.en.bin",
                "../../models/ggml-base.en.bin",
                "/Users/bhavukarora/IdeaProjects/void/models/ggml-base.en.bin",
            ];

            let mut final_path = "models/ggml-base.en.bin";
            for path in &model_paths {
                if std::path::Path::new(path).exists() {
                    println!("Found model at: {}", path);
                    final_path = path;
                    break;
                }
            }

            let stt_engine = match stt::SttEngine::new(final_path) {
                Ok(engine) => Arc::new(engine),
                Err(e) => {
                    let err_msg = format!("Failed to load STT Engine from {}: {}", final_path, e);
                    eprintln!("{}", err_msg);
                    let _ = sink.add(err_msg);
                    return;
                }
            };

            let audio_engine = match audio::AudioEngine::new() {
                Ok(engine) => engine,
                Err(e) => {
                    let err_msg = format!("Failed to load Audio Engine: {}", e);
                    eprintln!("{}", err_msg);
                    let _ = sink.add(err_msg);
                    return;
                }
            };
            
            let (mut recorder, _stream) = match audio_engine.start_recording() {
                Ok(res) => res,
                Err(e) => {
                    let err_msg = format!("Failed to start recording: {}", e);
                    eprintln!("{}", err_msg);
                    let _ = sink.add(err_msg);
                    return;
                }
            };

            println!("VOID daemon running cross-platform. Listening...");
            let _ = sink.add("System Online. Listening...".to_string());
            
            let mut interval = time::interval(Duration::from_secs(3));
            loop {
                interval.tick().await;

                let samples = recorder.fetch_all_resampled();
                if samples.is_empty() {
                    continue;
                }

                let stt_clone = Arc::clone(&stt_engine);
                let sink_clone = sink.clone();
                tokio::task::spawn_blocking(move || {
                    if let Ok(text) = stt_clone.transcribe(&samples) {
                        let trimmed = text.trim();
                        if !trimmed.is_empty() && trimmed != "[BLANK_AUDIO]" {
                            println!("Transcription: {}", trimmed);
                            let _ = sink_clone.add(trimmed.to_string());
                            intent::handle_command(trimmed);
                        }
                    }
                });
            }
        });
    });

    Ok(())
}
