# VOID (Voice Orchestrated Integrated Daemon)

VOID is a local, privacy-focused voice assistant built in Rust. It uses OpenAI's Whisper model (via `whisper-rs`) for speech-to-text and `cpal` for real-time audio capture. It allows you to control your system and applications using voice commands.

## Features

- **Local Speech-to-Text**: High-accuracy transcription using Whisper (GGML format).
- **Real-time Listening**: Monitors your default input device for wake words.
- **Wake Word Activation**: Responds to "Jarvis" or "System".
- **System Integration**: Launch apps, open IDE projects, and run terminal commands.

## Prerequisites

### 1. Rust Toolchain
Ensure you have Rust and Cargo installed:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. System Dependencies
On macOS, you may need to ensure your terminal has Microphone permissions (System Settings > Privacy & Security > Microphone).

### 3. Model File (Manual Download Required)
Due to size limits, the Whisper model is not included in the repository. You must download a GGML-compatible model:

1. Create a `models` directory in the project root:
   ```bash
   mkdir models
   ```
2. Download the `base.en` model (or any other size you prefer) from the [Hugging Face repository](https://huggingface.co/ggerganov/whisper.cpp/tree/main):
   - [ggml-base.en.bin](https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin) (~148 MB)
3. Place the downloaded file in the `models/` directory:
   ```text
   void/
   └── models/
       └── ggml-base.en.bin
   ```

## Installation & Running

1. **Clone the repository**:
   ```bash
   git clone <your-repo-url>
   cd void
   ```

2. **Build the project**:
   ```bash
   cargo build --release
   ```

3. **Run VOID**:
   ```bash
   cargo run --release
   ```

## Voice Commands

VOID listens for the wake words **"Jarvis"** or **"System"**. Try these commands:

- `"System, open IntelliJ"` - Opens the configured IdeaProjects directory.
- `"Jarvis, launch Chrome"` - Opens Google Chrome.
- `"System, terminal"` - Opens the default Terminal app.
- `"Jarvis, run server"` - Executes a placeholder terminal command.

## Project Structure

- `src/main.rs`: Entry point and main orchestration loop.
- `src/stt.rs`: Whisper engine integration.
- `src/audio.rs`: Real-time audio capture and 16kHz resampling.
- `src/intent.rs`: Command parsing and logic.
- `src/executor.rs`: System command execution (AppleScript/Shell).

## License

MIT
