use enigo::{Enigo, Keyboard, Settings};

pub fn send_keystroke(input: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut enigo = Enigo::new(&Settings::default())?;
    enigo.text(input)?;
    Ok(())
}
