# Talkity

Speech-to-text-to-keystroke

## How to use?

1. Get the quantized Parakeet model from https://blob.handy.computer/parakeet-v3-int8.tar.gz
  - Put it inside `MODEL_PATH` (see `main.rs`)
1. Debug build and run with `cargo run`
1. Push to talk
  - Default keybind is Right Alt + Right Shift
  - Change `ACTIVATION_KEY_1` and `2` in `main.rs` to change the keybind
1. Release build with `cargo release`, see Justfile

---

Dependencies:
* rdev: key listener
* cpal & hound: audio capture
* transcribe-rs w/ parakeet: transcription model
* enigo: send keystroke
