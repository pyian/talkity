use std::io;
use std::process::{Command, Stdio};

pub(crate) fn notify(message: &str) -> io::Result<()> {
    // display notification "Message" with title "Title"
    let command = format!(
        "display notification \"{}\" with title \"Talkity\"",
        message
    );
    let status = Command::new("osascript")
        .args(["-e", &command])
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("osascript failed with exit code: {:?}", status.code()),
        ));
    }

    Ok(())
}
