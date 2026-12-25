//! Takes over the terminal and gives it back.

use std::{
    io::{self, Write},
    process::{Command, Stdio},
};

fn stty(args: &[&str]) -> io::Result<String> {
    let output = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other("stty failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Width and height of the terminal.
pub fn size() -> Option<(usize, usize)> {
    let size = stty(&["size"]).ok()?;
    let (height, width) = size.split_once(' ')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

/// Takes over the terminal, and gives it back when dropped, even after a panic.
pub struct Screen {
    settings: String,
}

impl Screen {
    pub fn open() -> io::Result<Self> {
        let screen = Screen {
            settings: stty(&["-g"])?,
        };
        // Pass on every key at once, without showing it.
        stty(&["-icanon", "-echo", "-isig", "min", "1"])?;
        // Second screen, no cursor, no line wrapping.
        print!("\x1b[?1049h\x1b[?25l\x1b[?7l");
        io::stdout().flush()?;
        Ok(screen)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = write!(out, "\x1b[0m\x1b[?7h\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
        let _ = stty(&[&self.settings]);
    }
}
