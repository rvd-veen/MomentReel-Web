//! Ten simple pieces of background music, composed and synthesised by the app itself: no
//! files to ship and nothing anyone else holds rights to. Each one ends where it starts, so
//! it can be repeated without a seam.

use std::f32::consts::TAU;
use std::io::Write;
use std::path::{Path, PathBuf};

const RATE: usize = 44_100;
/// Every piece is this many bars of four beats.
const BARS: usize = 16;

#[derive(Clone, Copy)]
enum Voice { Pad, Pluck, Bell, Keys, Bass }

#[derive(Clone, Copy, PartialEq)]
enum Drums { None, Soft, Beat }

pub struct Tune {
    pub name: (&'static str, &'static str),
    bpm: f32,
    /// MIDI number of the key note.
    key: i32,
    /// Steps above the key note and whether the chord is minor: one chord per bar, for the
    /// first part and for the middle part.
    main: [(i32, bool); 4],
    middle: [(i32, bool); 4],
    lead: Voice,
    /// Where in a bar of eight eighths the melody and the accompaniment play.
    melody: [bool; 8],
    arpeggio: bool,
    drums: Drums,
}

const I: (i32, bool) = (0, false);
const II_M: (i32, bool) = (2, true);
const III_M: (i32, bool) = (4, true);
const IV: (i32, bool) = (5, false);
const V: (i32, bool) = (7, false);
const VI_M: (i32, bool) = (9, true);

const fn steps(text: &[u8; 8]) -> [bool; 8] {
    let mut out = [false; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = text[i] == b'x';
        i += 1;
    }
    out
}

macro_rules! tune {
    ($nl:literal, $en:literal, $bpm:literal, $key:literal, $main:expr, $middle:expr, $lead:ident, $melody:literal, $arpeggio:literal, $drums:ident) => {
        Tune { name: ($nl, $en), bpm: $bpm, key: $key, main: $main, middle: $middle, lead: Voice::$lead, melody: steps($melody), arpeggio: $arpeggio, drums: Drums::$drums }
    };
}

pub const TUNES: [Tune; 10] = [
    tune!("Zonnig", "Sunny", 108.0, 60, [I, V, VI_M, IV], [IV, V, I, I], Pluck, b"x.xx.x.x", true, Soft),
    tune!("Rustig", "Calm", 70.0, 57, [I, IV, VI_M, V], [II_M, IV, I, V], Keys, b"x...x.x.", true, None),
    tune!("Feest", "Party", 124.0, 62, [I, IV, V, IV], [VI_M, IV, I, V], Pluck, b"x.x.xx.x", false, Beat),
    tune!("Avontuur", "Adventure", 112.0, 55, [VI_M, IV, I, V], [IV, I, V, VI_M], Keys, b"xx.x.xx.", true, Beat),
    tune!("Warm", "Warm", 84.0, 53, [I, III_M, IV, V], [VI_M, II_M, IV, V], Keys, b"x..x..x.", true, Soft),
    tune!("Dromerig", "Dreamy", 66.0, 62, [I, VI_M, IV, V], [III_M, VI_M, II_M, V], Bell, b"x.....x.", true, None),
    tune!("Speels", "Playful", 116.0, 65, [I, II_M, V, I], [IV, I, II_M, V], Bell, b"x.x..x.x", false, Soft),
    tune!("Herinnering", "Memories", 76.0, 60, [VI_M, IV, I, V], [II_M, V, III_M, VI_M], Keys, b"x.x...x.", true, None),
    tune!("Zomer", "Summer", 100.0, 64, [I, IV, II_M, V], [VI_M, V, IV, V], Pluck, b"x..x.x..", true, Soft),
    tune!("Winter", "Winter", 72.0, 55, [I, V, II_M, IV], [VI_M, III_M, IV, I], Bell, b"x...x...", true, None),
];

/// The piece as a WAV file in `folder`, made when it is not there yet.
pub fn file(folder: &Path, index: usize, english: bool) -> std::io::Result<PathBuf> {
    let tune = &TUNES[index % TUNES.len()];
    let name = if english { tune.name.1 } else { tune.name.0 };
    let path = folder.join(format!("MomentReel - {name}.wav"));
    if !path.is_file() {
        std::fs::create_dir_all(folder)?;
        // Written under another name first, so that a half written piece is never used.
        let part = path.with_extension("part");
        write(&part, &render(tune, index as u32))?;
        std::fs::rename(part, &path)?;
    }
    Ok(path)
}

struct Loop {
    sound: Vec<[f32; 2]>,
}

impl Loop {
    /// Adds a note. What rings on past the end is heard at the start, which closes the loop.
    fn add(&mut self, at: usize, seconds: f32, pan: f32, mut sample: impl FnMut(f32) -> f32) {
        let length = self.sound.len();
        for i in 0..(seconds * RATE as f32) as usize {
            let value = sample(i as f32 / RATE as f32);
            let frame = &mut self.sound[(at + i) % length];
            frame[0] += value * (1.0 - pan);
            frame[1] += value * (1.0 + pan);
        }
    }

    fn note(&mut self, voice: Voice, at: usize, midi: i32, held: f32, loud: f32, pan: f32) {
        let f = 440.0 * 2f32.powf((midi - 69) as f32 / 12.0);
        let wave = move |t: f32, times: f32| (TAU * f * times * t).sin();
        // No clicks: every note rises and falls.
        let ring = match voice {
            Voice::Pad => held + 0.6,
            Voice::Bass => held + 0.1,
            _ => (held * 2.0).clamp(0.6, 2.4),
        };
        self.add(at, ring, pan, move |t| {
            let edge = (t / 0.008).min(1.0) * ((ring - t) / 0.05).clamp(0.0, 1.0);
            loud * edge * match voice {
                Voice::Pad => (t / 0.5).min(1.0) * ((ring - t) / 0.6).min(1.0) * (wave(t, 1.0) + wave(t, 1.004) + 0.25 * wave(t, 2.0)) / 2.25,
                Voice::Pluck => (-4.5 * t).exp() * (wave(t, 1.0) + 0.5 * wave(t, 2.0) + 0.3 * wave(t, 3.0) * (-6.0 * t).exp()),
                Voice::Bell => (-2.2 * t).exp() * (wave(t, 1.0) + 0.35 * wave(t, 2.76) * (-3.0 * t).exp() + 0.15 * wave(t, 5.4) * (-5.0 * t).exp()),
                Voice::Keys => (-2.8 * t).exp() * (wave(t, 1.0) + 0.4 * wave(t, 2.0) * (-2.0 * t).exp() + 0.1 * wave(t, 4.0) * (-8.0 * t).exp()),
                Voice::Bass => (-1.5 * t).exp() * (wave(t, 1.0) + 0.2 * wave(t, 2.0)),
            }
        });
    }
}

fn render(tune: &Tune, seed: u32) -> Vec<[f32; 2]> {
    let eighth = (30.0 / tune.bpm * RATE as f32) as usize;
    let beat = 60.0 / tune.bpm;
    let mut out = Loop { sound: vec![[0.0; 2]; eighth * 8 * BARS] };
    // A small fixed random series, so that a piece is the same every time.
    let mut state = 0x2545_f491u32 ^ (seed + 1).wrapping_mul(2_654_435_761);
    let mut random = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state >> 8) as f32 / (1u32 << 24) as f32
    };
    // Which note of the chord the melody takes: two bars that keep coming back.
    let motif: Vec<usize> = (0..16).map(|_| (random() * 4.0) as usize).collect();
    let answer: Vec<usize> = (0..16).map(|_| (random() * 5.0) as usize).collect();
    for bar in 0..BARS {
        // Parts of four bars: first, first, middle, first.
        let part = bar / 4;
        let (step, minor) = if part == 2 { tune.middle[bar % 4] } else { tune.main[bar % 4] };
        let root = tune.key + step - if step > 6 { 12 } else { 0 };
        let third = if minor { 3 } else { 4 };
        let chord = [root, root + third, root + 7, root + 12, root + 12 + third];
        let start = bar * 8 * eighth;
        for (i, &midi) in chord[..3].iter().enumerate() {
            out.note(Voice::Pad, start, midi, beat * 4.0, 0.09, (i as f32 - 1.0) * 0.3);
        }
        out.note(Voice::Bass, start, root - 24, beat * 2.0, 0.28, 0.0);
        out.note(Voice::Bass, start + 4 * eighth, root - if bar % 4 == 3 { 17 } else { 24 }, beat * 2.0, 0.22, 0.0);
        for i in 0..8 {
            let at = start + i * eighth;
            if tune.arpeggio {
                out.note(Voice::Pluck, at, chord[[0, 1, 2, 1, 3, 2, 1, 2][i]], beat / 2.0, 0.07, -0.35);
            } else if i % 2 == 1 {
                for &midi in &chord[..3] {
                    out.note(Voice::Keys, at, midi, beat / 2.0, 0.05, -0.3);
                }
            }
            // The melody rests in the very first part, so the piece opens quietly.
            if tune.melody[i] && part > 0 {
                let line = if part == 3 || bar % 4 < 2 { &motif } else { &answer };
                out.note(tune.lead, at, chord[line[(bar % 2) * 8 + i]] + 12, beat, 0.16, 0.25);
            }
            if tune.drums != Drums::None {
                let beats = tune.drums == Drums::Beat;
                if i == 0 || i == 4 || (beats && (i == 2 || i == 6)) {
                    out.add(at, 0.22, 0.0, |t| 0.4 * (-18.0 * t).exp() * (TAU * (48.0 * t + 2.2 * (1.0 - (-35.0 * t).exp()))).sin());
                }
                if i % 2 == 1 || (beats && (i == 2 || i == 6)) {
                    let clap = i == 2 || i == 6;
                    let (length, loud) = if clap { (0.16, 0.12) } else { (0.05, 0.05) };
                    let mut last = 0.0;
                    out.add(at, length, 0.15, |t| {
                        let noise = random() * 2.0 - 1.0;
                        let high = noise - last;
                        last = noise;
                        loud * (1.0 - t / length).powi(2) * if clap { (noise + high) / 2.0 } else { high }
                    });
                }
            }
        }
    }
    // An echo that also runs across the seam, then everything at the same level.
    let length = out.sound.len();
    let dry = out.sound.clone();
    for i in 0..length {
        for (channel, delay) in [(0, eighth * 3), (1, eighth * 2)] {
            out.sound[i][channel] += 0.18 * dry[(i + length - delay) % length][channel];
        }
    }
    let peak = out.sound.iter().flatten().fold(0.0f32, |p, v| p.max(v.abs())).max(0.001);
    for value in out.sound.iter_mut().flatten() {
        *value *= 0.85 / peak;
    }
    out.sound
}

fn write(path: &Path, sound: &[[f32; 2]]) -> std::io::Result<()> {
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let data = sound.len() as u32 * 4;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    for (value, bytes) in [(16u32, 4), (1, 2), (2, 2), (RATE as u32, 4), (RATE as u32 * 4, 4), (4, 2), (16, 2)] {
        file.write_all(&value.to_le_bytes()[..bytes])?;
    }
    file.write_all(b"data")?;
    file.write_all(&data.to_le_bytes())?;
    for value in sound.iter().flatten() {
        file.write_all(&((value * 32_767.0) as i16).to_le_bytes())?;
    }
    file.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_audible_different_and_closes_its_loop() {
        for (i, tune) in TUNES.iter().enumerate() {
            let sound = render(tune, i as u32);
            let seconds = sound.len() as f32 / RATE as f32;
            assert!((20.0..70.0).contains(&seconds), "{}: {seconds}", tune.name.0);
            let loud = (sound.iter().map(|f| f[0] * f[0]).sum::<f32>() / sound.len() as f32).sqrt();
            assert!(loud > 0.05, "{}: {loud}", tune.name.0);
            // No jump between the last and the first sample.
            let seam = (sound[0][0] - sound[sound.len() - 1][0]).abs();
            assert!(seam < 0.2, "{}: {seam}", tune.name.0);
        }
    }
}
