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

/// How much of the server making a video may use: 0 calm, 1 half, anything else all of it.
/// Holds for this thread and for the programs it starts afterwards, such as FFmpeg.
#[cfg(target_os = "linux")]
pub fn limit_load(load: u64) {
    let (part, nice) = match load {
        0 => (4, 19),
        1 => (2, 10),
        _ => return,
    };
    // Safety: both calls only read and change the scheduling of the calling thread, and the
    // set is a plain block of bits of the size that is passed along.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, nice);
        let size = std::mem::size_of::<libc::cpu_set_t>();
        let mut now: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(0, size, &mut now) != 0 {
            return;
        }
        // Only cores that the container was given.
        let given: Vec<usize> = (0..libc::CPU_SETSIZE as usize).filter(|&c| libc::CPU_ISSET(c, &now)).collect();
        let mut fewer: libc::cpu_set_t = std::mem::zeroed();
        for &core in given.iter().take((given.len() / part).max(1)) {
            libc::CPU_SET(core, &mut fewer);
        }
        libc::sched_setaffinity(0, size, &fewer);
    }
}

#[cfg(not(target_os = "linux"))]
pub fn limit_load(_load: u64) {}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::process::Command;

    /// Cores and niceness of a program started from a thread with this load.
    fn child(load: u64) -> (usize, i32) {
        std::thread::spawn(move || {
            super::limit_load(load);
            let cores = Command::new("nproc").env_remove("OMP_NUM_THREADS").output().unwrap().stdout;
            let nice = Command::new("nice").output().unwrap().stdout;
            let number = |b: Vec<u8>| String::from_utf8(b).unwrap().trim().parse::<i32>().unwrap();
            (number(cores) as usize, number(nice))
        })
        .join()
        .unwrap()
    }

    #[test]
    fn started_programs_get_less_of_the_server() {
        let (all, nice) = child(2);
        assert_eq!(child(1), ((all / 2).max(1), 10));
        assert_eq!(child(0), ((all / 4).max(1), 19));
        // Nothing sticks to the rest of the server.
        assert_eq!(child(2), (all, nice));
    }
}
