//! The little that the conversion needs from the operating system.

use std::io;
use std::path::Path;
use std::process::{Child, Command};

/// Moves a file and fails if the destination exists. Works across volumes.
pub fn move_no_replace(from: &Path, to: &Path) -> io::Result<()> {
    let mut target = std::fs::File::create_new(to)?;
    let copied = std::fs::File::open(from).and_then(|mut s| io::copy(&mut s, &mut target));
    if let Err(e) = copied {
        let _ = std::fs::remove_file(to);
        return Err(e);
    }
    std::fs::remove_file(from)
}

pub fn hide_console(_command: &mut Command) {}

pub fn set_paused(child: &Child, paused: bool) -> bool {
    let signal = if paused { "-STOP" } else { "-CONT" };
    Command::new("kill").args([signal, &child.id().to_string()]).status().is_ok_and(|s| s.success())
}

/// The container ends all processes together.
pub fn kill_with_parent(_child: &Child) {}

/// Only Windows can fail to guard a child.
pub fn take_unguarded() -> bool {
    false
}
