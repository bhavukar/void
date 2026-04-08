use anyhow::Result;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub struct SttEngine {
    context: WhisperContext,
}

impl SttEngine {
    pub fn new(model_path: &str) -> Result<Self> {
        let context = WhisperContext::new_with_params(model_path, WhisperContextParameters::default())?;
        Ok(Self { context })
    }

    pub fn transcribe(&self, samples: &[f32]) -> Result<String> {
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(4);
        params.set_language(Some("en"));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        let mut state = self.context.create_state()?;
        state.full(params, samples)?;

        let mut transcription = String::new();
        let num_segments = state.full_n_segments()?;
        for i in 0..num_segments {
            let segment = state.full_get_segment_text(i)?;
            transcription.push_str(&segment);
        }

        Ok(transcription)
    }
}
