use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::HeapRb;
use std::sync::Arc;

pub struct AudioEngine {
    device: cpal::Device,
    config: cpal::SupportedStreamConfig,
}

pub struct AudioRecorder {
    ring_buffer_consumer: ringbuf::Consumer<f32, Arc<HeapRb<f32>>>,
    native_sample_rate: u32,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .context("No input device found. Check macOS System Settings > Privacy > Microphone.")?;
        
        let config = device.default_input_config()?;
        let native_rate = config.sample_rate().0;
        println!("Input Device Sample Rate: {}Hz", native_rate);
        Ok(Self { device, config })
    }

    pub fn start_recording(&self) -> Result<(AudioRecorder, cpal::Stream)> {
        let native_rate = self.config.sample_rate().0;
        // Ring buffer for ~10 seconds of native audio
        let rb = HeapRb::<f32>::new(native_rate as usize * 10);
        let (mut prod, cons) = rb.split();

        let stream = self.device.build_input_stream(
            &self.config.config(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                for &sample in data {
                    let _ = prod.push(sample);
                }
            },
            |err| eprintln!("Audio stream error: {}", err),
            None
        )?;

        stream.play()?;
        Ok((
            AudioRecorder { 
                ring_buffer_consumer: cons,
                native_sample_rate: native_rate,
            }, 
            stream
        ))
    }
}

impl AudioRecorder {
    pub fn fetch_all_resampled(&mut self) -> Vec<f32> {
        let mut raw_samples = Vec::new();
        while let Some(sample) = self.ring_buffer_consumer.pop() {
            raw_samples.push(sample);
        }

        if raw_samples.is_empty() {
            return Vec::new();
        }

        let target_rate = 16000.0;
        if self.native_sample_rate == 16000 {
            return raw_samples;
        }

        // Linear interpolation resampling
        let ratio = self.native_sample_rate as f64 / target_rate;
        let target_len = (raw_samples.len() as f64 / ratio).floor() as usize;
        let mut resampled = Vec::with_capacity(target_len);

        for i in 0..target_len {
            let pos = i as f64 * ratio;
            let index = pos.floor() as usize;
            let fract = pos - index as f64;

            if index + 1 < raw_samples.len() {
                let sample = (1.0 - fract as f32) * raw_samples[index] + (fract as f32) * raw_samples[index + 1];
                resampled.push(sample);
            } else {
                resampled.push(raw_samples[index]);
            }
        }

        resampled
    }
}
