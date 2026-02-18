use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use transcribe_rs::TranscriptionEngine;
use transcribe_rs::engines::parakeet::{ParakeetEngine, ParakeetModelParams};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use hound::{WavSpec, WavWriter};
use rdev::{EventType, Key, listen};
use std::sync::Mutex;

mod audio;
mod keystroke;
mod notify;
mod postprocess;

const MODEL_PATH: &str = "models/parakeet-tdt-0.6b-v3-int8";
const POLL_GLOBAL_KEY_LISTENER: u64 = 50; // ms
const POLL_STOP_RECORDING: u64 = 10; // ms

const ACTIVATION_KEY_1: Key = Key::AltGr;
const ACTIVATION_KEY_2: Key = Key::ShiftRight;

const TEMP_WAV: &str = "/tmp/output.wav";
const PARAKEET_SAMPLE_RATE: u32 = 16000; // Hz

fn record_while_held(stop_flag: Arc<AtomicBool>) -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("No input device available");
    let config = device.default_input_config()?;

    let spec = WavSpec {
        channels: config.channels(),
        sample_rate: PARAKEET_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let writer = WavWriter::create(TEMP_WAV, spec)?;
    let writer = Arc::new(Mutex::new(Some(writer)));
    let writer_clone = Arc::clone(&writer);

    let err_fn = |err| eprintln!("Stream error: {}", err);

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[f32], _: &_| {
                audio::write_input_data(
                    data,
                    &writer_clone,
                    config.sample_rate(),
                    PARAKEET_SAMPLE_RATE,
                )
            },
            err_fn,
            None,
        )?,
        _ => panic!("Unsupported sample format"),
    };

    stream.play()?;
    println!("Recording... release key to stop");

    // Poll until stop_flag is set
    while !stop_flag.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(POLL_STOP_RECORDING));
    }

    // Stop and finalize
    drop(stream);
    writer.lock().unwrap().take().unwrap().finalize()?;

    Ok(())
}

fn run_transcription_pipeline(
    engine: &mut ParakeetEngine,
) -> Result<(), Box<dyn std::error::Error>> {
    // resample::resample_wav(TEMP_WAV, TEMP_RESAMPLED_WAV)?;
    let result = engine.transcribe_file(&PathBuf::from(TEMP_WAV), None)?;

    println!("Transcribed: {}", result.text);
    let output = postprocess::postprocess_transcription(result.text);
    keystroke::send_keystroke(&output)?;

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key1_pressed = Arc::new(AtomicBool::new(false));
    let key2_pressed = Arc::new(AtomicBool::new(false));
    let key1_clone = Arc::clone(&key1_pressed);
    let key2_clone = Arc::clone(&key2_pressed);

    let is_recording = Arc::new(AtomicBool::new(false));
    let is_recording_clone = Arc::clone(&is_recording);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_flag_clone = Arc::clone(&stop_flag);

    // Spawn listener thread
    let _ = thread::spawn(move || {
        let callback = move |event: rdev::Event| {
            let both_pressed =
                || key1_clone.load(Ordering::Relaxed) && key2_clone.load(Ordering::Relaxed);

            match event.event_type {
                EventType::KeyPress(key) if key == ACTIVATION_KEY_1 => {
                    key1_clone.store(true, Ordering::Relaxed);
                    if !is_recording_clone.load(Ordering::Relaxed) && both_pressed() {
                        is_recording_clone.store(true, Ordering::Relaxed);
                    }
                }
                EventType::KeyPress(key) if key == ACTIVATION_KEY_2 => {
                    key2_clone.store(true, Ordering::Relaxed);
                    if !is_recording_clone.load(Ordering::Relaxed) && both_pressed() {
                        is_recording_clone.store(true, Ordering::Relaxed);
                    }
                }
                EventType::KeyRelease(key)
                    if key == ACTIVATION_KEY_1 || key == ACTIVATION_KEY_2 =>
                {
                    let was_recording = is_recording_clone.load(Ordering::Relaxed);
                    key1_clone.store(false, Ordering::Relaxed);
                    key2_clone.store(false, Ordering::Relaxed);
                    if was_recording {
                        stop_flag_clone.store(true, Ordering::Relaxed);
                    }
                }
                _ => {}
            }
        };

        // This blocks; errors usually mean accessibility permissions needed
        if let Err(e) = listen(callback) {
            eprintln!("Error starting listener: {:?}", e);
        }
    });

    println!("Preloading engine...");
    let mut engine = ParakeetEngine::new();
    engine.load_model_with_params(&PathBuf::from(MODEL_PATH), ParakeetModelParams::int8())?;

    loop {
        println!("\nReady for the next recording...");
        // Wait for recording to start
        while !is_recording.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(POLL_GLOBAL_KEY_LISTENER));
        }

        // Reset stop flag
        stop_flag.store(false, Ordering::Relaxed);

        // Record until key released
        if let Err(e) = record_while_held(Arc::clone(&stop_flag)) {
            notify::notify(&format!("Recording error: {}", e)).unwrap();
        }

        // Mark not recording
        is_recording.store(false, Ordering::Relaxed);

        if let Err(e) = run_transcription_pipeline(&mut engine) {
            notify::notify(&format!("Transcription error: {}", e)).unwrap();
        }
    }
}
