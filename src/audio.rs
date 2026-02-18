use hound::WavWriter;
use std::fs::File;
use std::io::BufWriter;
use std::sync::{Arc, Mutex};

pub(crate) fn speed_up_linear(audio: &[f32], speed: f32) -> Vec<f32> {
    let new_len = (audio.len() as f32 / speed) as usize;
    (0..new_len)
        .map(|i| {
            let src_pos = i as f32 * speed;
            let idx = src_pos as usize;
            let frac = src_pos - idx as f32;
            let x0 = audio[idx.min(audio.len() - 1)];
            let x1 = audio[(idx + 1).min(audio.len() - 1)];
            x0 + frac * (x1 - x0) // linear interpolation
        })
        .collect()
}

pub(crate) fn write_input_data(
    input: &[f32],
    writer: &Arc<Mutex<Option<WavWriter<BufWriter<File>>>>>,
    original_sample_rate: u32,
    target_sample_rate: u32,
) {
    let downsampled: Vec<f32> = input
        .iter()
        .step_by((original_sample_rate / target_sample_rate) as usize)
        .copied()
        .collect();
    // 1.4 is empirically derived (by my ears) from 44100 Hz to 16000 Hz downsample while preseving pitch
    let audio = speed_up_linear(&downsampled, 1.4);

    if let Ok(mut guard) = writer.try_lock() {
        if let Some(ref mut writer) = guard.as_mut() {
            for &sample in audio.iter() {
                let sample = (sample * i16::MAX as f32) as i16;
                let _ = writer.write_sample(sample);
            }
        }
    }
}
