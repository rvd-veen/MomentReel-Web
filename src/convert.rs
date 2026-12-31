//! FFmpeg conversion. Partial output only ever exists in the private temp folder.

use crate::i18n::Msg;
use crate::{photo, platform};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};

pub const EXTENSIONS: [&str; 8] = ["mp4", "mov", "avi", "mkv", "wmv", "webm", "m4v", "3gp"];
pub const PHOTO_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "bmp", "webp"];
pub const MUSIC_EXTENSIONS: [&str; 8] = ["mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "wma"];

/// Background music, with both volumes in percent.
#[derive(Clone, Debug)]
pub struct Music {
    pub path: PathBuf,
    pub volume: u32,
    pub video_volume: u32,
    /// Let the music rise at the start, and fall away at the end.
    pub fade_in: bool,
    pub fade_out: bool,
    /// Start the song again when it is shorter than the video; otherwise it just ends.
    pub repeat: bool,
    /// Make the music softer while something is heard in the video, such as talking.
    pub duck: bool,
}

/// Picture sizes on offer. The first is the Crystal Ball and the default.
pub const SIZES: [(u32, u32); 11] = [(480, 480), (720, 720), (1080, 1080), (1280, 720), (1920, 1080), (1080, 1920), (2560, 1440), (3840, 2160),
    (1080, 1350), (1440, 1800), (1440, 2560)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Normal,
    High,
    Best,
}

/// Size and quality of the videos that are made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Output {
    pub width: u32,
    pub height: u32,
    pub quality: Quality,
}

impl Output {
    pub const BALL: Output = Output { width: SIZES[0].0, height: SIZES[0].1, quality: Quality::Normal };

    /// Video bit rate in kbit/s; 1200 for the Crystal Ball.
    pub fn bitrate(&self) -> u32 {
        let pixels = f64::from(self.width * self.height) / f64::from(480 * 480);
        let factor = match self.quality {
            Quality::Normal => 1.0,
            Quality::High => 2.0,
            Quality::Best => 4.0,
        };
        (1200.0 * pixels.powf(0.75) * factor).round() as u32
    }

    fn small(&self) -> bool {
        self.width * self.height <= 720 * 576
    }

    /// The same settings for an encoder of the graphics card.
    fn card_codec(&self, encoder: &str) -> Vec<OsString> {
        let rate = format!("{}k", self.bitrate());
        let mut args = os(&["-c:v", encoder]);
        if self.small() {
            // What the Crystal Ball needs; the encoders spell it differently.
            let (profile, level) = match encoder {
                "h264_qsv" => ("baseline", "30"),
                "h264_amf" => ("constrained_baseline", "30"),
                _ => ("baseline", "3.0"),
            };
            args.extend(os(&["-profile:v", profile, "-level", level, "-bf", "0"]));
        } else {
            args.extend(os(&["-profile:v", "high"]));
        }
        args.extend(os(&["-pix_fmt", "nv12", "-b:v", &rate]));
        args
    }

    /// Added to the file name when the size is not the Crystal Ball's.
    fn suffix(&self) -> String {
        if (self.width, self.height) == SIZES[0] { String::new() } else { format!("_formaat-{}x{}", self.width, self.height) }
    }

    /// Encoder settings. Small pictures keep the profile that the Crystal Ball needs.
    fn video_codec(&self) -> Vec<OsString> {
        let mut args = os(&["-c:v", "libx264"]);
        if self.small() {
            args.extend(os(&["-profile:v", "baseline", "-level", "3.0"]));
        } else {
            args.extend(os(&["-profile:v", "high"]));
        }
        args.extend(os(&["-pix_fmt", "yuv420p", "-b:v", &format!("{}k", self.bitrate())]));
        args
    }
}

/// Whether the file name says that this video was made in another size than the Crystal Ball's.
pub fn other_size(video: &Path) -> bool {
    let stem = video.file_stem().unwrap_or_default().to_string_lossy();
    // name_formaat-WxH_date_time_id
    stem.rsplit('_').nth(3).is_some_and(|part| SIZES[1..].iter().any(|(w, h)| part == format!("formaat-{w}x{h}")))
}

/// How long a photo is shown unless the user chooses otherwise.
pub const PHOTO_SECONDS: u32 = 4;
pub const PHOTO_SECONDS_RANGE: std::ops::RangeInclusive<u32> = 1..=60;

#[derive(Clone, Debug)]
pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: Option<PathBuf>,
}

/// What the user can ask for while converting.
#[derive(Clone, Debug, Default)]
pub struct Control {
    /// Suspends FFmpeg until cleared.
    pub pause: Arc<AtomicBool>,
    /// Completes the current file, then makes the video from what is done.
    pub finish: Arc<AtomicBool>,
}

impl Control {
    fn finishing(&self) -> bool {
        self.finish.load(Ordering::SeqCst)
    }

    /// Waits between files while paused.
    fn hold(&self, cancel: &AtomicBool) {
        while self.pause.load(Ordering::SeqCst) && !self.finishing() && !cancel.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

#[derive(Clone, Debug)]
pub struct Job {
    pub sources: Vec<PathBuf>,
    pub destination: PathBuf,
    pub temp: PathBuf,
    pub fill: bool,
    pub combine: bool,
    /// Seconds per source, used for photos only.
    pub seconds: Vec<u32>,
    pub music: Option<Music>,
    pub output: Output,
    pub control: Control,
    /// Let the graphics card read the videos (Windows only).
    pub gpu: bool,
    /// Encoders of graphics cards to try for making the video; empty leaves it to the processor.
    pub encoders: Vec<&'static str>,
    /// For the tests: the card fails at this source.
    pub card_fails_at: Option<usize>,
    /// Changes per source; missing means unchanged.
    pub edits: Vec<Edit>,
    /// Fade every part in from black and out to black.
    pub fade: bool,
    /// Dissolve between source i-1 and i where `blend[i]`, like a film director cuts within one
    /// scene; empty means never. Where it is false the parts go through black (`fade`).
    pub blend: Vec<bool>,
    /// Bring the sound of every video to the same loudness.
    pub level: bool,
    /// The colour style of the whole video.
    pub style: Style,
    /// Let photos move slowly.
    pub motion: bool,
    /// Shown before the first part of a combined video.
    pub title: Option<Title>,
    /// Cuts every part to at most this many seconds; used for the sample.
    pub limit: Option<f64>,
}

/// A colour style for the whole video. Each is one mix of red, green and blue, so that the
/// preview in the window shows exactly what FFmpeg will make.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Style {
    #[default]
    Original,
    Vivid,
    Warm,
    Cool,
    Mono,
    Nostalgia,
}

impl Style {
    pub const ALL: [Style; 6] = [Style::Original, Style::Vivid, Style::Warm, Style::Cool, Style::Mono, Style::Nostalgia];

    pub fn key(self) -> &'static str {
        ["original", "vivid", "warm", "cool", "mono", "nostalgia"][self as usize]
    }

    pub fn from_key(key: &str) -> Style {
        Self::ALL.into_iter().find(|s| s.key() == key).unwrap_or_default()
    }

    /// How much of the old red, green and blue goes into each new one.
    fn mix(self) -> Option<[[f32; 3]; 3]> {
        Some(match self {
            Style::Original => return None,
            // Saturation times 1.35, around the brightness the eye sees.
            Style::Vivid => [[1.245, -0.205, -0.040], [-0.105, 1.145, -0.040], [-0.105, -0.205, 1.310]],
            Style::Warm => [[1.10, 0.0, 0.0], [0.0, 1.02, 0.0], [0.0, 0.0, 0.86]],
            Style::Cool => [[0.90, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.13]],
            Style::Mono => [[0.299, 0.587, 0.114]; 3],
            Style::Nostalgia => [[0.39, 0.75, 0.18], [0.34, 0.68, 0.16], [0.27, 0.53, 0.13]],
        })
    }

    fn filter(self) -> Option<String> {
        let m = self.mix()?;
        let names = ["rr", "rg", "rb", "gr", "gg", "gb", "br", "bg", "bb"];
        let parts: Vec<String> = names.iter().zip(m.iter().flatten()).map(|(n, v)| format!("{n}={v:.3}")).collect();
        Some(format!("colorchannelmixer={},format=yuv420p", parts.join(":")))
    }

    /// The same change on the pixels of a preview (red, green, blue, opacity).
    pub fn apply(self, pixels: &mut [u8]) {
        let Some(m) = self.mix() else { return };
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let old = [f32::from(pixel[0]), f32::from(pixel[1]), f32::from(pixel[2])];
            for (channel, row) in pixel.iter_mut().zip(m) {
                *channel = (row[0] * old[0] + row[1] * old[1] + row[2] * old[2]).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Adds the colour style to the picture of one part.
fn colour(args: &mut [OsString], style: Style) {
    if let (Some(filter), Some(i)) = (style.filter(), args.iter().position(|a| a == "-vf")) {
        args[i + 1] = format!("{},{filter}", args[i + 1].to_string_lossy()).into();
    }
}

/// What the user changed in one file. The file itself is never touched.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Edit {
    /// Quarter turns clockwise.
    pub turns: u8,
    /// Seconds left out at the start of a video.
    pub start: f64,
    /// Where a video stops, in seconds from its start.
    pub end: Option<f64>,
    /// Left and right swapped, after turning.
    pub mirror: bool,
    /// Degrees clockwise to straighten a slanted picture, within `TILT`.
    pub tilt: i8,
    pub speed: Speed,
    /// Darker (-1), as it is (0) or lighter (1).
    pub light: i8,
    /// Without the sound of the video itself; music stays.
    pub mute: bool,
}

/// The largest angle for straightening, in degrees either way.
pub const TILT: i8 = 15;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Speed {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl Speed {
    pub fn factor(self) -> f64 {
        match self {
            Speed::Slow => 0.5,
            Speed::Normal => 1.0,
            Speed::Fast => 2.0,
        }
    }
}

/// The filters that change how a picture looks, for in front of the scaling.
pub fn picture_filter(edit: &Edit) -> String {
    let mut filter = quarter_turns(edit.turns).to_string();
    if edit.mirror {
        filter.push_str("hflip,");
    }
    let tilt = edit.tilt.clamp(-TILT, TILT);
    if tilt != 0 {
        // Turned a little, then cut to the largest part of the same shape without black corners.
        let angle = f64::from(tilt).to_radians();
        let (cos, sin) = (angle.cos(), angle.sin().abs());
        let fit = format!("({cos:.6}+{sin:.6}*max(iw/ih,ih/iw))");
        filter.push_str(&format!("rotate={angle:.6}:ow=iw:oh=ih,crop=w='2*trunc(iw/(2*{fit}))':h='2*trunc(ih/(2*{fit}))',"));
    }
    match edit.light.signum() {
        1 => filter.push_str("eq=brightness=0.08:gamma=1.1,"),
        -1 => filter.push_str("eq=brightness=-0.08:gamma=0.92,"),
        _ => {}
    }
    filter
}

/// A short opening with a text.
#[derive(Clone, PartialEq, Debug)]
pub struct Title {
    pub text: String,
    /// On a dimmed first picture instead of black.
    pub on_picture: bool,
    /// A picture of the user's own behind the words; goes before `on_picture`.
    pub picture: Option<PathBuf>,
}

pub const TITLE_SECONDS: u32 = 3;
pub const TITLE_LENGTH: usize = 40;
const FADE: f64 = 0.4;
/// Length of one dissolve, and the distance between the places where a part can be cut.
pub const BLEND: f64 = 0.5;

/// The filter for a number of quarter turns clockwise.
pub fn quarter_turns(turns: u8) -> &'static str {
    match turns % 4 {
        1 => "transpose=1,",
        2 => "hflip,vflip,",
        3 => "transpose=2,",
        _ => "",
    }
}

/// The part of one source that ends up in the video.
struct Part {
    edit: Edit,
    start: f64,
    /// Seconds in the result, when known.
    length: Option<f64>,
    cut: bool,
    /// Decibels to add, so that this part is as loud as the others.
    gain: Option<f64>,
}

fn part(job: &Job, tools: &Tools, i: usize, cancel: &AtomicBool) -> Part {
    let source = &job.sources[i];
    let edit = job.edits.get(i).copied().unwrap_or_default();
    let photo = is_photo(source);
    let full = if photo { Some(f64::from(seconds_for(job, i))) } else { length(tools, source) };
    let (mut start, mut length, mut cut) = (0.0, full, false);
    if !photo {
        start = edit.start.max(0.0);
        if let Some(full) = full {
            start = start.min((full - 0.5).max(0.0));
        }
        let end = edit.end.filter(|e| *e > start && full.is_none_or(|f| *e < f));
        if start > 0.0 || end.is_some() {
            cut = true;
            length = end.or(full).map(|e| e - start);
        }
    }
    // From here on the length is that of the result.
    if !photo {
        length = length.map(|l| l / edit.speed.factor());
    }
    // Measured over the whole part, also for a sample: that must sound like the real video.
    let heard = job.level && !photo && !edit.mute && has_audio(tools, source);
    let gain = if heard { even_gain(tools, source, start, length.filter(|_| cut).map(|l| l * edit.speed.factor()), cancel, &job.control.pause) } else { None };
    if let Some(limit) = job.limit {
        if length.is_none_or(|l| l > limit) {
            (length, cut) = (Some(limit), true);
        }
    }
    Part { edit, start, length, cut, gain }
}

/// Loudness every video is brought to, in LUFS; usual for online video.
const LOUDNESS: f64 = -16.0;
/// Below this there is only hiss, which must not be turned up.
const QUIET: f64 = -45.0;
const MOST_GAIN: f64 = 15.0;

/// The number of decibels that brings this piece of sound to `LOUDNESS`.
fn even_gain(tools: &Tools, source: &Path, start: f64, seconds: Option<f64>, cancel: &AtomicBool, pause: &AtomicBool) -> Option<f64> {
    let mut args = os(&["-hide_banner", "-nostats"]);
    if start > 0.0 {
        args.extend(os(&["-ss", &format!("{start:.3}")]));
    }
    if let Some(seconds) = seconds {
        args.extend(os(&["-t", &format!("{seconds:.3}")]));
    }
    args.push("-i".into());
    args.push(source.into());
    args.extend(os(&["-vn", "-sn", "-dn", "-map", "0:a:0", "-af", "ebur128=framelog=verbose", "-f", "null", "-"]));
    // Run like every conversion, so that it pauses, cancels and ends with the app.
    let text = execute(&tools.ffmpeg, &args, cancel, pause, None, None).ok()?;
    // The summary at the end holds the loudness of the whole piece.
    let loudness: f64 = text.lines().rev().find_map(|l| l.trim().strip_prefix("I:")?.strip_suffix("LUFS")?.trim().parse().ok())?;
    (loudness > QUIET).then(|| (LOUDNESS - loudness).clamp(-MOST_GAIN, MOST_GAIN))
}

/// Adds the changes to the picture and sound, cutting and fading to the FFmpeg arguments of one part.
fn adjust(mut args: Vec<OsString>, part: &Part, (fade_in, fade_out): (bool, bool)) -> Vec<OsString> {
    let mut extra: Vec<OsString> = Vec::new();
    // A photo, or a video without sound, gets silence; there is nothing to change about that.
    let silence = args.iter().any(|a| a.to_string_lossy().starts_with("anullsrc="));
    let speed = if args.iter().any(|a| a == "image2") { Speed::Normal } else { part.edit.speed };
    let mut sound: Vec<String> = Vec::new();
    if !silence {
        if speed != Speed::Normal {
            sound.push(format!("atempo={}", speed.factor()));
        }
        if let Some(gain) = part.gain {
            // The limiter keeps sudden bangs from distorting after turning up.
            sound.push(format!("volume={gain:.1}dB,alimiter=limit=0.95:level=disabled"));
        }
        if part.edit.mute {
            sound.push("volume=0".into());
        }
    }
    if let Some(i) = args.iter().position(|a| a == "-vf") {
        let mut before = picture_filter(&part.edit);
        if speed != Speed::Normal {
            before.push_str(&format!("setpts=PTS/{},", speed.factor()));
        }
        let mut filter = args[i + 1].to_string_lossy().replacen("scale=", &format!("{before}scale="), 1);
        if let Some(length) = part.length {
            let (d, out) = fade_times(length);
            if fade_in {
                filter.push_str(&format!(",fade=t=in:st=0:d={d:.3}"));
                sound.push(format!("afade=t=in:st=0:d={d:.3}"));
            }
            if fade_out {
                filter.push_str(&format!(",fade=t=out:st={out:.3}:d={d:.3}"));
                sound.push(format!("afade=t=out:st={out:.3}:d={d:.3}"));
            }
        }
        args[i + 1] = filter.into();
    }
    if !sound.is_empty() {
        extra.extend(os(&["-af", &sound.join(",")]));
    }
    if let Some(length) = part.length.filter(|_| part.cut) {
        extra.extend(os(&["-t", &format!("{length:.3}")]));
    }
    let output = args.len() - 1;
    args.splice(output..output, extra);
    if part.start > 0.0 {
        let input = args.iter().position(|a| a == "-i").unwrap_or(0);
        args.splice(input..input, os(&["-ss", &format!("{:.3}", part.start)]));
    }
    args
}

/// Length of one fade and where the fade out starts.
fn fade_times(length: f64) -> (f64, f64) {
    let d = FADE.min(length / 3.0);
    (d, length - d)
}

/// What to do with a file that cannot be converted while making one video.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Skip,
    SkipAll,
    Stop,
}

#[derive(Debug)]
pub enum Event {
    /// Waits until the answer arrives; no answer possible means stop.
    Ask { name: String, reason: Msg, reply: Sender<Answer> },
    Status(Msg),
    Log(Msg),
    /// What makes the video now.
    Encoder(Msg),
    Progress(usize),
    Finished { ok: usize, failed: usize, cancelled: bool },
}

#[derive(Debug)]
enum Failure {
    Cancelled,
    Message(Msg),
}

fn raw(e: impl ToString) -> Failure {
    Failure::Message(Msg::Raw(e.to_string()))
}

fn has_extension(path: &Path, list: &[&str]) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| list.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

pub fn is_video(path: &Path) -> bool {
    has_extension(path, &EXTENSIONS)
}

pub fn is_music(path: &Path) -> bool {
    has_extension(path, &MUSIC_EXTENSIONS)
}

pub fn is_photo(path: &Path) -> bool {
    has_extension(path, &PHOTO_EXTENSIONS)
}

/// When the video or photo was made: what the camera stored, otherwise the file date.
pub fn made(path: &Path) -> Option<SystemTime> {
    let stored = if is_photo(path) { taken(path) } else { recorded(path) };
    stored.or_else(|| std::fs::metadata(path).and_then(|m| m.modified()).ok())
}

fn taken(path: &Path) -> Option<SystemTime> {
    let text = photo::exif(path).taken?;
    let local = chrono::NaiveDateTime::parse_from_str(&text, "%Y:%m:%d %H:%M:%S").ok()?;
    Some(local.and_local_timezone(chrono::Local).earliest()?.into())
}

/// Finds "20261228_190800", "2026-12-28 19.08.00", "IMG-20261228-WA0001" and the like.
/// The second value tells whether the time of day was in the name too; without it noon is used.
pub fn date_from_name(name: &str) -> Option<(chrono::NaiveDateTime, bool)> {
    let runs: Vec<&str> = name.split(|c: char| !c.is_ascii_digit()).filter(|r| !r.is_empty()).collect();
    let number = |text: &str| text.parse::<u32>().ok();
    let day = |y: &str, m: &str, d: &str| {
        let year = number(y).filter(|y| (1995..2100).contains(y))?;
        chrono::NaiveDate::from_ymd_opt(year as i32, number(m)?, number(d)?)
    };
    let clock = |h: &str, m: &str, s: &str| chrono::NaiveTime::from_hms_opt(number(h)?, number(m)?, number(s)?);
    // Six digits or more: HHMMSS, sometimes followed by milliseconds.
    let joined = |t: &str| (t.len() == 6 || t.len() == 9).then(|| clock(&t[..2], &t[2..4], &t[4..6])).flatten();
    for (i, run) in runs.iter().enumerate() {
        let (date, rest) = match run.len() {
            14 => (day(&run[..4], &run[4..6], &run[6..8]), None),
            8 => (day(&run[..4], &run[4..6], &run[6..]), Some(i + 1)),
            4 if runs.len() > i + 2 && runs[i + 1].len() == 2 && runs[i + 2].len() == 2 => (day(run, runs[i + 1], runs[i + 2]), Some(i + 3)),
            _ => continue,
        };
        let Some(date) = date else { continue };
        let time = match rest {
            None => clock(&run[8..10], &run[10..12], &run[12..]),
            Some(at) => runs.get(at).and_then(|r| joined(r)).or_else(|| match runs.get(at..at + 3) {
                Some([h, m, s]) if h.len() == 2 && m.len() == 2 && s.len() == 2 => clock(h, m, s),
                _ => None,
            }),
        };
        let noon = chrono::NaiveTime::from_hms_opt(12, 0, 0)?;
        return Some((date.and_time(time.unwrap_or(noon)), time.is_some()));
    }
    None
}

/// "IMG_1234" is ("img_", 1234): the series of a camera and the place in it.
pub fn numbered(path: &Path) -> Option<(String, i64)> {
    let stem = path.file_stem()?.to_string_lossy().to_lowercase();
    let start = stem.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let digits = &stem[start..];
    // Longer numbers are dates or identifiers, not a counter.
    if !(3..=6).contains(&digits.len()) || start == 0 {
        return None;
    }
    Some((stem[..start].to_string(), digits.parse().ok()?))
}

pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Oldest first, so that the most recent one ends up last.
pub fn sort_oldest_first(files: &mut [PathBuf]) {
    files.sort_by_cached_key(|f| made(f).unwrap_or(SystemTime::UNIX_EPOCH));
}

/// Recording time stored in MP4, MOV, M4V and 3GP files (`moov/mvhd`). It survives copying,
/// unlike the file date. `None` for other formats or when the camera did not set it.
pub fn recorded(path: &Path) -> Option<SystemTime> {
    let mut file = std::fs::File::open(path).ok()?;
    let end = file.metadata().ok()?.len();
    let moov = find_box(&mut file, 0, end, b"moov")?;
    let mvhd = find_box(&mut file, moov.0, moov.1, b"mvhd")?;
    file.seek(SeekFrom::Start(mvhd.0)).ok()?;
    let mut data = [0u8; 12];
    file.read_exact(&mut data).ok()?;
    let seconds = if data[0] == 1 {
        u64::from_be_bytes(data[4..12].try_into().ok()?)
    } else {
        u64::from(u32::from_be_bytes(data[4..8].try_into().ok()?))
    };
    // The format counts from 1904; anything before 1970 means "not set".
    SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(seconds.checked_sub(2_082_844_800).filter(|s| *s > 0)?))
}

/// Start and end of the content of the first box of this kind between `from` and `to`.
fn find_box(file: &mut std::fs::File, mut from: u64, to: u64, kind: &[u8; 4]) -> Option<(u64, u64)> {
    while from.checked_add(8)? <= to {
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut head = [0u8; 8];
        file.read_exact(&mut head).ok()?;
        let (mut size, mut header) = (u64::from(u32::from_be_bytes(head[..4].try_into().ok()?)), 8);
        if size == 1 {
            let mut large = [0u8; 8];
            file.read_exact(&mut large).ok()?;
            (size, header) = (u64::from_be_bytes(large), 16);
        } else if size == 0 {
            size = to - from;
        }
        let next = from.checked_add(size).filter(|n| size >= header && *n <= to)?;
        if &head[4..] == kind {
            return Some((from + header, next));
        }
        from = next;
    }
    None
}

pub fn safe_base_name(base: &str) -> String {
    let mut out = String::new();
    let mut replaced = false;
    for c in base.chars() {
        if c.is_alphanumeric() || c == '_' || c == '-' {
            out.push(c);
            replaced = false;
        } else if !replaced {
            out.push('_');
            replaced = true;
        }
    }
    let out = out.trim_matches('_');
    if out.is_empty() { "Video".into() } else { out.into() }
}

pub fn random_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn unique_video_path(folder: &Path, base: &str) -> PathBuf {
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    loop {
        let id = random_id()[..8].to_uppercase();
        let candidate = folder.join(format!("{}_{stamp}_{id}.mp4", safe_base_name(base)));
        if !candidate.exists() {
            return candidate;
        }
    }
}

/// Removes leftovers of earlier interrupted sessions.
pub fn clean_temp(temp: &Path, older_than: Duration) {
    let Ok(entries) = std::fs::read_dir(temp) else { return };
    for entry in entries.flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > older_than);
        if !old {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            let _ = std::fs::remove_dir_all(path);
        } else {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub(crate) fn video_filter(fill: bool, output: &Output) -> String {
    let (w, h) = (output.width, output.height);
    if fill {
        format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},setsar=1,fps=30")
    } else {
        format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30")
    }
}

pub(crate) fn os(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

/// Runs FFmpeg and kills it when cancellation is requested.
fn run(ffmpeg: &Path, args: &[OsString], cancel: &AtomicBool, pause: &AtomicBool) -> Result<(), Failure> {
    execute(ffmpeg, args, cancel, pause, None, None).map(|_| ())
}

/// Like `run`, and returns what FFmpeg reported. With `stall`, FFmpeg is stopped when it
/// makes no progress for that long; pauses do not count.
fn execute(ffmpeg: &Path, args: &[OsString], cancel: &AtomicBool, pause: &AtomicBool, stall: Option<Duration>, folder: Option<&Path>) -> Result<String, Failure> {
    if cancel.load(Ordering::SeqCst) {
        return Err(Failure::Cancelled);
    }
    let mut command = Command::new(ffmpeg);
    if let Some(folder) = folder {
        command.current_dir(folder);
    }
    if stall.is_some() {
        command.args(["-nostats", "-progress", "pipe:1"]);
    }
    command.args(args).stdin(Stdio::null()).stderr(Stdio::piped())
        .stdout(if stall.is_some() { Stdio::piped() } else { Stdio::null() });
    platform::hide_console(&mut command);
    let mut child = command.spawn().map_err(|e| raw(format!("FFmpeg: {e}")))?;
    platform::kill_with_parent(&child);
    let mut stderr = child.stderr.take().expect("piped stderr");
    let reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stderr.read_to_end(&mut buffer);
        String::from_utf8_lossy(&buffer).into_owned()
    });
    // Each change of the number of frames or the position counts as progress.
    let beats = Arc::new(AtomicU64::new(0));
    if let Some(out) = child.stdout.take() {
        let beats = beats.clone();
        std::thread::spawn(move || {
            let mut last = (String::new(), String::new());
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                let slot = if line.starts_with("frame=") { &mut last.0 } else if line.starts_with("out_time_us=") { &mut last.1 } else { continue };
                if *slot != line {
                    *slot = line;
                    beats.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
    }
    let (mut seen, mut since) = (0, Instant::now());
    let mut paused = false;
    let status = loop {
        let wanted = pause.load(Ordering::SeqCst);
        if wanted != paused && platform::set_paused(&child, wanted) {
            paused = wanted;
        }
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                let now = beats.load(Ordering::Relaxed);
                if now != seen || paused {
                    (seen, since) = (now, Instant::now());
                } else if stall.is_some_and(|limit| since.elapsed() > limit) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Failure::Message(Msg::Stalled));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                return Err(raw(e));
            }
        }
    };
    let errors = reader.join().unwrap_or_default();
    match status {
        _ if cancel.load(Ordering::SeqCst) => Err(Failure::Cancelled),
        Some(s) if s.success() => Ok(errors),
        Some(s) => Err(raw(match errors.lines().rev().find(|l| !l.trim().is_empty()) {
            Some(line) => line.trim().to_string(),
            // A crash leaves no message; the exit code says what happened.
            None => format!("FFmpeg error ({s})"),
        })),
        None => Err(raw("FFmpeg error")),
    }
}

/// The same conversion with the video decoded by the graphics card.
pub fn gpu_decode(args: &[OsString]) -> Vec<OsString> {
    let mut args = args.to_vec();
    let input = args.iter().position(|a| a == "-i").unwrap_or(0);
    args.splice(input..input, os(&["-hwaccel", "vaapi"]));
    args
}

/// How long the graphics card may make no progress before the processor takes over.
const STALL: Duration = Duration::from_secs(60);

/// Whether a converted video is as long as its source. Without both lengths there is nothing to compare.
pub fn complete(source: Option<f64>, made: Option<f64>) -> bool {
    match (source, made) {
        (Some(source), Some(made)) => made >= source - (source * 0.02).max(1.0),
        (Some(_), None) => false,
        _ => true,
    }
}

/// Stops the process when it makes no progress; for the tests of the watchdog.
pub fn run_with_limit(ffmpeg: &Path, args: &[OsString], limit: Duration) -> Result<(), Msg> {
    let never = AtomicBool::new(false);
    match execute(ffmpeg, args, &never, &never, Some(limit), None) {
        Ok(_) => Ok(()),
        Err(Failure::Message(m)) => Err(m),
        Err(Failure::Cancelled) => Ok(()),
    }
}

/// The encoders of Intel, NVIDIA and AMD, in the order they are tried.
pub const CARD_ENCODERS: [&str; 3] = ["h264_qsv", "h264_nvenc", "h264_amf"];

/// The same command with the video made by the graphics card.
fn with_encoder(args: &[OsString], output: &Output, encoder: &str) -> Vec<OsString> {
    let mut args = args.to_vec();
    if let Some(at) = args.iter().position(|a| a == "-c:v") {
        let old = output.video_codec().len();
        args.splice(at..at + old, output.card_codec(encoder));
    }
    // Each card has its own name for "a forced picture can be cut at"; AMD has none, and a part
    // that then cannot be cut keeps a plain cut.
    if let Some(at) = args.iter().position(|a| a == "-forced-idr") {
        match encoder {
            "h264_qsv" => args[at] = "-forced_idr".into(),
            "h264_amf" => drop(args.drain(at..at + 2)),
            _ => {}
        }
    }
    args
}

/// The first encoder that really makes a small video with the wanted profile. FFmpeg lists
/// encoders for cards that are not there, so each one is tried.
fn find_encoder(job: &Job, tools: &Tools, cancel: &AtomicBool) -> Option<&'static str> {
    let test = job.temp.join(format!("{}.probe.mp4", random_id()));
    let size = format!("color=c=gray:s={}x{}:r=30:d=0.3", job.output.width, job.output.height);
    let found = job.encoders.iter().copied().find(|encoder| {
        let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", &size]);
        args.extend(job.output.card_codec(encoder));
        args.push(test.clone().into());
        let tried = execute(&tools.ffmpeg, &args, cancel, &job.control.pause, Some(Duration::from_secs(20)), None);
        // In the container log, so that it can be seen why the card is not used.
        if let Err(problem) = &tried {
            eprintln!("{encoder} does not work here: {problem:?}");
        }
        let made = tried.is_ok();
        let good = made && has_content(&test) && (!job.output.small() || fits_the_ball(tools, &test));
        let _ = std::fs::remove_file(&test);
        good
    });
    found
}

/// Whether a video has the profile and level that small devices need.
fn fits_the_ball(tools: &Tools, video: &Path) -> bool {
    let Some(ffprobe) = &tools.ffprobe else { return false };
    let mut command = Command::new(ffprobe);
    command.args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=profile,level", "-of", "csv=p=0"]).arg(video);
    platform::hide_console(&mut command);
    let Ok(out) = command.output() else { return false };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut parts = text.trim().split(',');
    let profile = parts.next().unwrap_or_default();
    let level: u32 = parts.next().and_then(|l| l.parse().ok()).unwrap_or(99);
    profile.contains("Baseline") && level <= 30
}

/// What the card is called for the user.
fn card_name(encoder: &str) -> &'static str {
    match encoder {
        "h264_qsv" => "Intel Quick Sync",
        "h264_nvenc" => "NVIDIA NVENC",
        "h264_amf" => "AMD AMF",
        _ => "GPU",
    }
}

/// Use of the graphics card during one job.
struct Gpu {
    on: bool,
    failed_in_a_row: u32,
    /// Makes the video, until it fails once.
    encoder: Option<&'static str>,
}

impl Gpu {
    /// Makes one part, with the encoder of the card while that works. Returns whether the card
    /// made it. When the processor can do what the card could not, the card is not used again.
    #[allow(clippy::too_many_arguments)]
    fn make(&mut self, job: &Job, tools: &Tools, i: usize, args: &[OsString], target: &Path,
        cancel: &AtomicBool, send: &dyn Fn(Event), expected: Option<f64>) -> Result<bool, Failure> {
        let source = &job.sources[i];
        let photo = is_photo(source);
        let pause = &job.control.pause;
        if let Some(encoder) = self.encoder {
            let mut card = with_encoder(args, &job.output, encoder);
            if job.card_fails_at == Some(i) {
                card.insert(card.len() - 1, "-no_such_option".into());
            }
            // Reading with the card may fail while making works, so videos go the usual way:
            // first with both on the card, then reading on the processor.
            let made = if photo {
                execute(&tools.ffmpeg, &card, cancel, pause, Some(STALL), None).map(drop)
            } else {
                self.convert(tools, &card, source, target, cancel, pause, send, expected, Some(STALL))
            };
            match made {
                Err(Failure::Cancelled) => return Err(Failure::Cancelled),
                Ok(()) if has_content(target) && (photo || complete(expected, length(tools, target))) => return Ok(true),
                _ => {
                    let _ = std::fs::remove_file(target);
                }
            }
        }
        if photo {
            run(&tools.ffmpeg, args, cancel, pause)?;
        } else {
            self.convert(tools, args, source, target, cancel, pause, send, expected, None)?;
        }
        if self.encoder.is_some() && has_content(target) {
            self.card_lost(file_name(source), send);
        }
        Ok(false)
    }

    fn card_lost(&mut self, name: String, send: &dyn Fn(Event)) {
        self.encoder = None;
        send(Event::Log(Msg::CardEncodeFailed(name)));
        send(Event::Encoder(Msg::MadeByProcessor));
    }

    /// Reads the video with the graphics card when allowed; the processor takes over when that
    /// fails, hangs or gives a video that is too short.
    #[allow(clippy::too_many_arguments)]
    fn convert(&mut self, tools: &Tools, args: &[OsString], source: &Path, target: &Path,
        cancel: &AtomicBool, pause: &AtomicBool, send: &dyn Fn(Event), expected: Option<f64>, stall: Option<Duration>) -> Result<(), Failure> {
        let plain = || execute(&tools.ffmpeg, args, cancel, pause, stall, None).map(drop);
        if !self.on {
            return plain();
        }
        let name = file_name(source);
        let problem = match execute(&tools.ffmpeg, &gpu_decode(args), cancel, pause, Some(STALL), None) {
            Err(Failure::Cancelled) => return Err(Failure::Cancelled),
            Err(Failure::Message(e)) => e,
            Ok(report) if has_content(target) && complete(expected, length(tools, target)) => {
                self.failed_in_a_row = 0;
                // FFmpeg itself goes back to the processor when the card cannot start.
                if report.contains("hwaccel") || report.contains("Device creation failed") {
                    send(Event::Log(Msg::GpuUnavailable(name)));
                }
                return Ok(());
            }
            Ok(_) => Msg::GpuShort,
        };
        plain()?;
        // Only now it is clear that the card was the problem, not the file.
        send(Event::Log(Msg::GpuFallback { name, reason: Box::new(problem) }));
        self.failed_in_a_row += 1;
        if self.failed_in_a_row == 3 {
            self.on = false;
            send(Event::Log(Msg::GpuOff));
        }
        Ok(())
    }
}

fn has_content(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.len() > 0)
}

pub fn has_audio(tools: &Tools, source: &Path) -> bool {
    let Some(ffprobe) = &tools.ffprobe else { return false };
    let mut command = Command::new(ffprobe);
    command.args(["-v", "error", "-select_streams", "a:0", "-show_entries", "stream=index", "-of", "csv=p=0"]).arg(source);
    platform::hide_console(&mut command);
    command.output().is_ok_and(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
}

/// Length in seconds, when ffprobe can tell.
pub fn length(tools: &Tools, video: &Path) -> Option<f64> {
    let mut command = Command::new(tools.ffprobe.as_ref()?);
    command.args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"]).arg(video);
    platform::hide_console(&mut command);
    String::from_utf8_lossy(&command.output().ok()?.stdout).trim().parse().ok().filter(|s| *s > 0.0)
}

/// Width and height as a video or photo is shown: a turned phone picture upright.
pub fn dimensions(tools: &Tools, file: &Path) -> Option<(u32, u32)> {
    let photo = is_photo(file);
    let mut command = Command::new(tools.ffprobe.as_ref()?);
    command.args(["-v", "error"]);
    if photo {
        command.args(["-f", "image2", "-pattern_type", "none"]);
    }
    command.args(["-select_streams", "v:0", "-show_entries", "stream=width,height:stream_side_data=rotation", "-of", "default=noprint_wrappers=1"]).arg(file);
    platform::hide_console(&mut command);
    let out = command.output().ok()?.stdout;
    let text = String::from_utf8_lossy(&out);
    let number = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.trim().parse::<i32>().ok());
    let (width, height) = (u32::try_from(number("width=")?).ok()?, u32::try_from(number("height=")?).ok()?);
    let turned = if photo { photo::exif(file).orientation >= 5 } else { number("rotation=").is_some_and(|r| r.abs() % 180 == 90) };
    Some(if turned { (height, width) } else { (width, height) })
}

/// The size that suits the material: as sharp as it is, without blowing it up. Videos decide;
/// photos only when there are no videos. Each entry is (photo, width, height).
pub fn recommended(files: &[(bool, u32, u32)]) -> Option<(u32, u32)> {
    let videos = files.iter().any(|f| !f.0);
    let pool: Vec<_> = files.iter().filter(|f| f.0 != videos).collect();
    if pool.is_empty() {
        return None;
    }
    if pool.iter().filter(|f| f.2 > f.1).count() * 2 > pool.len() {
        return Some((1080, 1920));
    }
    // The height each one has in a 16:9 picture; the middle one counts.
    let mut heights: Vec<u32> = pool.iter().map(|f| f.2.max(f.1 * 9 / 16)).collect();
    heights.sort_unstable();
    Some(match heights[heights.len() / 2] {
        2000.. => (3840, 2160),
        1400.. => (2560, 1440),
        1000.. => (1920, 1080),
        _ => (1280, 720),
    })
}

pub const FADE_IN: f64 = 1.5;
pub const FADE_OUT: f64 = 2.0;

/// Lays the music under a finished video. The picture is copied as it is.
pub fn music_args(video: &Path, target: &Path, music: &Music, audio: bool, length: Option<f64>, song: Option<f64>) -> Vec<OsString> {
    let volume = |percent: u32| f64::from(percent.min(100)) / 100.0;
    let mut track = format!("aformat=sample_rates=44100:channel_layouts=stereo,volume={}", volume(music.volume));
    if let Some(length) = length {
        // Where the music is heard last: a song that is not repeated may end before the video.
        let end = song.filter(|s| !music.repeat && *s < length).unwrap_or(length);
        if music.fade_in {
            track.push_str(&format!(",afade=t=in:st=0:d={:.3}", end.min(FADE_IN)));
        }
        if music.fade_out {
            let fade = end.min(FADE_OUT);
            track.push_str(&format!(",afade=t=out:st={:.3}:d={fade:.3}", end - fade));
        }
    }
    if !music.repeat {
        // Silence after the song, so that the video is not cut off with it.
        track.push_str(",apad");
    }
    const MIX: &str = "amix=inputs=2:duration=first:normalize=0,alimiter=limit=0.95:level=disabled[out]";
    let filter = if audio && music.duck && music.video_volume > 0 {
        // The video's own sound, limited to where voices are, holds the music down.
        format!("[0:a:0]aformat=sample_rates=44100:channel_layouts=stereo,volume={},asplit=2[own][heard];[heard]highpass=f=200,lowpass=f=3500[key];\
            [1:a:0]{track}[music];[music][key]sidechaincompress=threshold=0.03:ratio=6:attack=150:release=900[low];[own][low]{MIX}",
            volume(music.video_volume))
    } else if audio {
        format!("[0:a:0]volume={}[own];[1:a:0]{track}[music];[own][music]{MIX}", volume(music.video_volume))
    } else {
        format!("[1:a:0]{track}[out]")
    };
    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-i"]);
    args.push(video.into());
    if music.repeat {
        args.extend(os(&["-stream_loop", "-1"]));
    }
    args.push("-i".into());
    args.push(music.path.clone().into());
    args.push("-filter_complex".into());
    args.push(filter.into());
    args.extend(os(&["-map", "0:v:0", "-map", "[out]", "-c:v", "copy", "-c:a", "aac", "-b:a", "128k", "-ar", "44100", "-ac", "2"]));
    match length {
        Some(length) => args.extend(os(&["-t", &format!("{length:.3}")])),
        None => args.push("-shortest".into()),
    }
    args.extend(os(&["-movflags", "+faststart"]));
    args.push(target.into());
    args
}

/// Replaces `video` (a file in the temp folder) by a copy with the music.
fn add_music(job: &Job, tools: &Tools, video: &Path, cancel: &AtomicBool) -> Result<(), Failure> {
    let Some(music) = &job.music else { return Ok(()) };
    let mixed = video.with_extension("music.mp4");
    let args = music_args(video, &mixed, music, has_audio(tools, video), length(tools, video), length(tools, &music.path));
    let result = match run(&tools.ffmpeg, &args, cancel, &job.control.pause) {
        Err(Failure::Cancelled) => Err(Failure::Cancelled),
        Ok(()) if has_content(&mixed) => std::fs::rename(&mixed, video).map_err(raw),
        _ => Err(Failure::Message(Msg::MusicFailed(file_name(&music.path)))),
    };
    let _ = std::fs::remove_file(&mixed);
    result
}

pub fn single_args(source: &Path, target: &Path, fill: bool, output: &Output) -> Vec<OsString> {
    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-i"]);
    args.push(source.into());
    args.extend(os(&["-vf", &video_filter(fill, output)]));
    args.extend(output.video_codec());
    args.extend(os(&["-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart"]));
    args.push(target.into());
    args
}

/// Turns a photo upright from its EXIF data, so that every FFmpeg version gives the same result.
pub fn turn_filter(source: &Path) -> &'static str {
    match photo::exif(source).orientation {
        2 => "hflip,",
        3 => "hflip,vflip,",
        4 => "vflip,",
        5 => "transpose=0,",
        6 => "transpose=1,",
        7 => "transpose=3,",
        8 => "transpose=2,",
        _ => "",
    }
}

/// A still picture as a clip with silence, in the same format as the video segments.
pub fn photo_args(source: &Path, target: &Path, fill: bool, seconds: u32, output: &Output) -> Vec<OsString> {
    let turn = turn_filter(source);
    // The camera data is removed first: newer FFmpeg versions would otherwise pass the
    // orientation on to the MP4, and the turned picture would be turned a second time.
    let filter = format!("sidedata=mode=delete,{turn}{},format=yuv420p", video_filter(fill, output).replace(":force_original", ":out_range=tv:force_original"));
    // No file name patterns: a "%" in the name is just a character.
    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-noautorotate", "-f", "image2",
        "-pattern_type", "none", "-loop", "1", "-framerate", "30", "-i"]);
    args.push(source.into());
    args.extend(os(&["-f", "lavfi", "-i", "anullsrc=channel_layout=stereo:sample_rate=44100", "-vf"]));
    args.push(filter.into());
    args.extend(os(&["-map", "0:v:0", "-map", "1:a:0"]));
    args.extend(output.video_codec());
    args.extend(os(&["-color_range", "tv", "-r", "30", "-c:a", "aac", "-b:a", "128k", "-t"]));
    args.push(seconds.to_string().into());
    args.extend(os(&["-movflags", "+faststart"]));
    args.push(target.into());
    args
}

/// Lets a photo move slowly: closer for one, further away for the next.
fn add_motion(args: &mut [OsString], output: &Output, seconds: u32, closer: bool) {
    let Some(i) = args.iter().position(|a| a == "-vf") else { return };
    let (w, h) = (output.width, output.height);
    // Moving over a larger picture keeps it from trembling; above full HD that costs too much.
    let room = if w.max(h) <= 1920 { 2 } else { 1 };
    let frames = seconds * 30;
    let zoom = if closer { format!("1+0.1*on/{frames}") } else { format!("1.1-0.1*on/{frames}") };
    let filter = format!("{},scale={}:{},zoompan=z='{zoom}':x='iw/2-iw/zoom/2':y='ih/2-ih/zoom/2':d=1:s={w}x{h}:fps=30,format=yuv420p",
        args[i + 1].to_string_lossy(), w * room, h * room);
    args[i + 1] = filter.into();
}

fn seconds_for(job: &Job, i: usize) -> u32 {
    let seconds = job.seconds.get(i).copied().unwrap_or(PHOTO_SECONDS);
    seconds.clamp(*PHOTO_SECONDS_RANGE.start(), *PHOTO_SECONDS_RANGE.end())
}

pub fn segment_args(source: &Path, target: &Path, fill: bool, audio: bool, output: &Output) -> Vec<OsString> {
    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-i"]);
    args.push(source.into());
    if !audio {
        args.extend(os(&["-f", "lavfi", "-i", "anullsrc=channel_layout=stereo:sample_rate=44100"]));
    }
    args.extend(os(&["-vf", &video_filter(fill, output), "-map", "0:v:0", "-map",
        if audio { "0:a:0" } else { "1:a:0" }]));
    args.extend(output.video_codec());
    args.extend(os(&["-r", "30", "-c:a", "aac", "-b:a", "128k"]));
    if audio {
        args.extend(os(&["-ar", "44100", "-ac", "2"]));
    } else {
        args.push("-shortest".into());
    }
    args.extend(os(&["-movflags", "+faststart"]));
    args.push(target.into());
    args
}

/// Why a file failed, in words for the user.
fn reason(message: Msg) -> Msg {
    match explain(message) {
        Msg::Raw(detail) => Msg::CannotRead(detail),
        other => other,
    }
}

fn ask(name: String, reason: Msg, cancel: &AtomicBool, send: &dyn Fn(Event)) -> Result<Answer, Failure> {
    let (reply, answer) = channel();
    send(Event::Ask { name, reason, reply });
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(Failure::Cancelled);
        }
        match answer.recv_timeout(Duration::from_millis(50)) {
            Ok(answer) => return Ok(answer),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(Answer::Stop),
        }
    }
}

/// Makes the parts of the card again with the processor.
/// Makes the encoder put a full picture every `BLEND` seconds, where a part can be cut without
/// encoding it again.
fn cuttable(args: &mut Vec<OsString>) {
    let output = args.len() - 1;
    args.splice(output..output, os(&["-force_key_frames", &format!("expr:gte(t,n_forced*{BLEND})"), "-forced-idr", "1"]));
}

/// Which sides of part `i` go through black.
fn fades(job: &Job, i: usize, titled: bool) -> (bool, bool) {
    if job.blend.is_empty() {
        return (job.fade, job.fade);
    }
    let dissolves = |at: usize| job.blend.get(at).copied().unwrap_or(false);
    (job.fade && !(if i == 0 { titled } else { dissolves(i) }), job.fade && !dissolves(i + 1))
}

/// Replaces each place marked for a dissolve by a short piece in which one part goes over into
/// the next. Only those pieces are encoded again; the rest is copied. A part that cannot be cut
/// as expected is left whole, with a plain cut.
fn dissolve(job: &Job, tools: &Tools, work: &Path, parts: &[(PathBuf, bool)], encoder: Option<&str>, cancel: &AtomicBool) -> Result<Vec<PathBuf>, Failure> {
    let pause = &job.control.pause;
    let lengths: Vec<f64> = parts.iter().map(|(p, _)| length(tools, p).unwrap_or(0.0)).collect();
    // Where the tail of each part starts, and whether it dissolves into the next one.
    let tail = |i: usize| ((lengths[i] - BLEND) / BLEND + 0.01).floor() * BLEND;
    let mut blend = vec![false; parts.len()];
    for i in 1..parts.len() {
        let head = if blend[i - 1] { BLEND } else { 0.0 };
        // Both parts need something left between their dissolves.
        blend[i] = parts[i].1 && tail(i - 1) - head >= BLEND - 0.01 && lengths[i] >= 2.0 * BLEND - 0.01;
    }
    let mut cut = Vec::new();
    for i in 0..parts.len() {
        job.control.hold(cancel);
        let head = blend[i];
        let has_tail = blend.get(i + 1).copied().unwrap_or(false);
        let mut times = Vec::new();
        if head {
            times.push(BLEND);
        }
        if has_tail {
            times.push(tail(i));
        }
        if times.is_empty() {
            cut.push((None, parts[i].0.clone(), None));
            continue;
        }
        let at: Vec<String> = times.iter().map(|t| format!("{:.3}", t - 0.01)).collect();
        let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-i"]);
        args.push(parts[i].0.clone().into());
        args.extend(os(&["-map", "0", "-c", "copy", "-f", "segment", "-segment_times", &at.join(","), "-reset_timestamps", "1"]));
        args.push(work.join(format!("piece{i}_%d.mp4")).into());
        run(&tools.ffmpeg, &args, cancel, pause)?;
        let mut pieces = (0..=times.len()).map(|n| work.join(format!("piece{i}_{n}.mp4")));
        let first = head.then(|| pieces.next().unwrap_or_default());
        let body = pieces.next().unwrap_or_default();
        let last = has_tail.then(|| pieces.next().unwrap_or_default());
        cut.push((first, body, last));
    }
    let mut out = Vec::new();
    for i in 0..parts.len() {
        if blend[i] {
            let (before, after) = (cut[i - 1].2.clone().unwrap_or_default(), cut[i].0.clone().unwrap_or_default());
            let whole = length(tools, &before).filter(|_| has_content(&after));
            match whole {
                Some(seconds) if seconds >= BLEND - 0.05 && length(tools, &after).is_some_and(|l| (l - BLEND).abs() < 0.1) => {
                    let target = work.join(format!("over{i}.mp4"));
                    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-i"]);
                    args.push(before.into());
                    args.push("-i".into());
                    args.push(after.into());
                    args.extend(os(&["-filter_complex", &format!(
                        "[0:v]settb=AVTB,fps=30[a];[1:v]settb=AVTB,fps=30[b];[a][b]xfade=transition=fade:duration={BLEND}:offset={:.3},format=yuv420p[v];[0:a][1:a]acrossfade=d={BLEND}[s]",
                        (seconds - BLEND).max(0.0)), "-map", "[v]", "-map", "[s]"]));
                    args.extend(job.output.video_codec());
                    args.extend(os(&["-r", "30", "-c:a", "aac", "-b:a", "128k", "-ar", "44100", "-ac", "2"]));
                    args.push(target.clone().into());
                    if let Some(encoder) = encoder {
                        args = with_encoder(&args, &job.output, encoder);
                    }
                    execute(&tools.ffmpeg, &args, cancel, pause, encoder.map(|_| STALL), None)?;
                    out.push(target);
                }
                // The cut did not fall where it was asked: keep every second of both parts.
                _ => out.extend([before, after]),
            }
        }
        out.push(cut[i].1.clone());
    }
    Ok(out)
}

fn remake(job: &Job, tools: &Tools, parts: &mut Vec<(PathBuf, Vec<OsString>)>, cancel: &AtomicBool, send: &dyn Fn(Event)) -> Result<(), Failure> {
    let n = parts.len();
    for (i, (_, args)) in parts.drain(..).enumerate() {
        job.control.hold(cancel);
        send(Event::Status(Msg::Remaking { i: i + 1, n }));
        run(&tools.ffmpeg, &args, cancel, &job.control.pause)?;
    }
    Ok(())
}

/// Returns the video, the sources that are in it and how many were not reached.
fn combine(job: &Job, tools: &Tools, work: &Path, gpu: &mut Gpu, cancel: &AtomicBool, send: &dyn Fn(Event)) -> Result<(PathBuf, Vec<String>, usize), Failure> {
    let fail = |e: std::io::Error| raw(e);
    std::fs::create_dir_all(work).map_err(fail)?;
    // The parts in order, each with whether it dissolves from the one before.
    let mut parts: Vec<(PathBuf, bool)> = Vec::new();
    let titled = job.title.as_ref().is_some_and(|t| !t.text.trim().is_empty());
    let mut used = Vec::new();
    let mut skip_all = false;
    let mut left = 0;
    let mut first: Option<PathBuf> = None;
    // Parts made by the card, with how the processor makes them. All parts of one video must
    // come from the same encoder, so they are made again when the card gives up.
    let mut by_card: Vec<(PathBuf, Vec<OsString>)> = Vec::new();
    for (i, source) in job.sources.iter().enumerate() {
        job.control.hold(cancel);
        if job.control.finishing() && !used.is_empty() {
            left = job.sources.len() - i;
            break;
        }
        send(Event::Status(Msg::Preparing { i: i + 1, n: job.sources.len(), name: file_name(source) }));
        let segment = work.join(format!("segment_{}.mp4", random_id()));
        let part = part(job, tools, i, cancel);
        let mut args = if is_photo(source) {
            photo_args(source, &segment, job.fill, seconds_for(job, i), &job.output)
        } else {
            segment_args(source, &segment, job.fill, has_audio(tools, source), &job.output)
        };
        if job.motion && is_photo(source) {
            add_motion(&mut args, &job.output, seconds_for(job, i), i % 2 == 0);
        }
        let mut args = adjust(args, &part, fades(job, i, titled));
        colour(&mut args, job.style);
        if !job.blend.is_empty() {
            cuttable(&mut args);
        }
        let result = gpu.make(job, tools, i, &args, &segment, cancel, send, part.length);
        let problem = match result {
            Err(Failure::Cancelled) => return Err(Failure::Cancelled),
            Ok(card) if has_content(&segment) => {
                if card {
                    by_card.push((segment.clone(), args));
                } else if gpu.encoder.is_none() {
                    remake(job, tools, &mut by_card, cancel, send)?;
                }
                None
            }
            Err(Failure::Message(e)) => Some(reason(e)),
            Ok(_) => Some(Msg::Damaged),
        };
        if let Some(problem) = problem {
            let name = file_name(source);
            if !skip_all {
                match ask(name.clone(), problem.clone(), cancel, send)? {
                    Answer::Skip => {}
                    Answer::SkipAll => skip_all = true,
                    Answer::Stop => return Err(Failure::Message(Msg::ConvertFailed(name))),
                }
            }
            send(Event::Log(Msg::ItemError { name, error: Box::new(problem) }));
            send(Event::Progress(i + 1));
            continue;
        }
        used.push(file_name(source));
        parts.push((segment.clone(), job.blend.get(i).copied().unwrap_or(false)));
        first.get_or_insert(segment);
        send(Event::Progress(i + 1));
    }
    if used.is_empty() {
        return Err(Failure::Message(Msg::NothingLeft));
    }
    if let Some(title) = job.title.as_ref().filter(|t| !t.text.trim().is_empty()) {
        let mut made = title_segment(job, tools, work, title, first.as_deref(), gpu.encoder, cancel);
        if let (Some(_), Err(Failure::Message(_))) = (gpu.encoder, &made) {
            gpu.card_lost(title.text.clone(), send);
            remake(job, tools, &mut by_card, cancel, send)?;
            made = title_segment(job, tools, work, title, first.as_deref(), None, cancel);
        }
        match made {
            Ok(segment) => {
                if let Some(next) = parts.first_mut() {
                    next.1 = !job.blend.is_empty();
                }
                parts.insert(0, (segment, false));
            }
            Err(Failure::Cancelled) => return Err(Failure::Cancelled),
            Err(Failure::Message(e)) => send(Event::Log(Msg::TitleFailed(Box::new(explain(e))))),
        }
    }
    let files = if parts.iter().any(|(_, blend)| *blend) {
        send(Event::Status(Msg::Merging));
        let mut joined = dissolve(job, tools, work, &parts, gpu.encoder, cancel);
        if let (Some(_), Err(Failure::Message(_))) = (gpu.encoder, &joined) {
            // All pieces of one video must come from the same encoder.
            gpu.card_lost("Overgang".into(), send);
            remake(job, tools, &mut by_card, cancel, send)?;
            if let Some(title) = job.title.as_ref().filter(|_| titled) {
                title_segment(job, tools, work, title, first.as_deref(), None, cancel)?;
            }
            joined = dissolve(job, tools, work, &parts, None, cancel);
        }
        joined?
    } else {
        parts.into_iter().map(|(path, _)| path).collect()
    };
    let list: String = files.iter()
        .map(|f| format!("file '{}'\n", f.to_string_lossy().replace('\\', "/").replace('\'', "'\\''")))
        .collect();
    let concat = work.join("concat.txt");
    std::fs::write(&concat, list).map_err(fail)?;
    let partial = work.join("combined.partial.mp4");
    send(Event::Status(Msg::Merging));
    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i"]);
    args.push(concat.into());
    args.extend(os(&["-c", "copy", "-movflags", "+faststart"]));
    args.push(partial.clone().into());
    run(&tools.ffmpeg, &args, cancel, &job.control.pause)?;
    if !has_content(&partial) {
        return Err(raw("FFmpeg"));
    }
    if job.music.is_some() {
        send(Event::Status(Msg::AddingMusic));
        add_music(job, tools, &partial, cancel)?;
    }
    let target = unique_video_path(&job.destination, &format!("Samengevoegde_video{}", job.output.suffix()));
    platform::move_no_replace(&partial, &target).map_err(fail)?;
    Ok((target, used, left))
}

/// Replaces the common technical messages of FFmpeg and Windows by a readable one.
pub fn explain(message: Msg) -> Msg {
    let Msg::Raw(text) = &message else { return message };
    let text = text.to_lowercase();
    let has = |needle: &str| text.contains(needle);
    if has("no space left") || has("os error 112") {
        Msg::DiskFull
    } else if has("invalid data found") || has("moov atom not found") {
        Msg::Damaged
    } else if has("permission denied") || has("os error 5)") {
        Msg::NoAccess
    } else {
        message
    }
}

/// Converts all sources. Blocks; run it on a worker thread.
pub fn process(job: &Job, tools: &Tools, cancel: &AtomicBool, send: &dyn Fn(Event)) {
    let (mut ok, mut failed) = (0, 0);
    let mut gpu = Gpu { on: job.gpu && Path::new("/dev/dri").exists(), failed_in_a_row: 0, encoder: None };
    let _ = std::fs::create_dir_all(&job.temp);
    if !job.encoders.is_empty() {
        gpu.encoder = find_encoder(job, tools, cancel);
        match gpu.encoder {
            Some(encoder) => send(Event::Encoder(Msg::MadeByCard(card_name(encoder).into()))),
            None => {
                send(Event::Log(Msg::NoCardEncoder));
                send(Event::Encoder(Msg::MadeByProcessor));
            }
        }
    }
    if job.combine {
        let work = job.temp.join(random_id());
        let result = combine(job, tools, &work, &mut gpu, cancel, send);
        let _ = std::fs::remove_dir_all(&work);
        match result {
            Ok((target, used, left)) => {
                ok = 1;
                failed = job.sources.len() - used.len() - left;
                if let Some(last) = used.last().filter(|_| left > 0) {
                    send(Event::Log(Msg::PartOnly { used: used.len(), left, last: last.clone() }));
                }
                send(Event::Progress(job.sources.len() + 1));
                send(Event::Log(Msg::CombinedFile(target.display().to_string())));
                send(Event::Log(Msg::OrderUsed));
                for name in used {
                    send(Event::Log(Msg::Item(name)));
                }
            }
            Err(Failure::Message(e)) => {
                failed = 1;
                send(Event::Log(Msg::CombineError(Box::new(explain(e)))));
            }
            Err(Failure::Cancelled) => {}
        }
    } else {
        for (i, source) in job.sources.iter().enumerate() {
            job.control.hold(cancel);
            if cancel.load(Ordering::SeqCst) {
                break;
            }
            if job.control.finishing() && i > 0 {
                send(Event::Log(Msg::PartOnly { used: ok, left: job.sources.len() - i, last: file_name(&job.sources[i - 1]) }));
                break;
            }
            let name = file_name(source);
            send(Event::Status(Msg::Processing { i: i + 1, n: job.sources.len(), name: name.clone() }));
            let base = source.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let target = unique_video_path(&job.destination, &format!("{base}{}", job.output.suffix()));
            let partial = job.temp.join(format!("{}.partial.mp4", random_id()));
            let part = part(job, tools, i, cancel);
            let mut args = if is_photo(source) {
                photo_args(source, &partial, job.fill, seconds_for(job, i), &job.output)
            } else {
                single_args(source, &partial, job.fill, &job.output)
            };
            if job.motion && is_photo(source) {
                add_motion(&mut args, &job.output, seconds_for(job, i), i % 2 == 0);
            }
            let mut args = adjust(args, &part, (job.fade, job.fade));
            colour(&mut args, job.style);
            let converted = gpu.make(job, tools, i, &args, &partial, cancel, send, part.length);
            let result = converted.and_then(|_| {
                if has_content(&partial) { add_music(job, tools, &partial, cancel) } else { Ok(()) }
            });
            match result {
                Ok(()) if has_content(&partial) => match platform::move_no_replace(&partial, &target) {
                    Ok(()) => {
                        ok += 1;
                        send(Event::Log(Msg::Ok(file_name(&target))));
                        send(Event::Log(Msg::OriginalKept(name)));
                    }
                    Err(e) => {
                        failed += 1;
                        send(Event::Log(Msg::SaveError(e.to_string())));
                        send(Event::Log(explain(Msg::Raw(e.to_string()))));
                    }
                },
                Err(Failure::Cancelled) => {
                    let _ = std::fs::remove_file(&partial);
                    break;
                }
                other => {
                    failed += 1;
                    let error = match other {
                        Err(Failure::Message(e)) => reason(e),
                        _ => Msg::Damaged,
                    };
                    send(Event::Log(Msg::ItemError { name, error: Box::new(error) }));
                }
            }
            let _ = std::fs::remove_file(&partial);
            send(Event::Progress(i + 1));
        }
    }
    if platform::take_unguarded() {
        send(Event::Log(Msg::NoProcessGuard));
    }
    send(Event::Finished { ok, failed, cancelled: cancel.load(Ordering::SeqCst) });
}

/// The font for the title: the one of Windows, or a common one elsewhere (for the tests).
fn title_font() -> Option<&'static Path> {
    ["C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\arial.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
        .into_iter().map(Path::new).find(|p| p.is_file())
}

/// Breaks a title into short lines, so that it stays inside the picture.
pub fn title_lines(text: &str) -> Vec<String> {
    const WIDTH: usize = 18;
    let text: String = text.trim().chars().take(TITLE_LENGTH).collect();
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let chars: Vec<char> = word.chars().collect();
        for piece in chars.chunks(WIDTH) {
            let piece: String = piece.iter().collect();
            match lines.last_mut() {
                Some(line) if line.chars().count() + 1 + piece.chars().count() <= WIDTH => {
                    line.push(' ');
                    line.push_str(&piece);
                }
                _ => lines.push(piece),
            }
        }
    }
    lines
}

/// Makes the opening in the same format as the other parts. FFmpeg runs inside `work`, so
/// that the filter needs no paths (and no escaping of them).
fn title_segment(job: &Job, tools: &Tools, work: &Path, title: &Title, first: Option<&Path>, encoder: Option<&str>, cancel: &AtomicBool) -> Result<PathBuf, Failure> {
    let font = title_font().ok_or_else(|| raw("font"))?;
    std::fs::copy(font, work.join("font.ttf")).map_err(raw)?;
    let (w, h) = (job.output.width, job.output.height);
    let size = w.min(h) / 14;
    let line_height = f64::from(size) * 1.35;
    let lines = title_lines(&title.text);
    let top = (f64::from(h) - line_height * lines.len() as f64) / 2.0;
    let mut filters = Vec::new();
    let own = title.picture.as_deref().filter(|p| p.is_file());
    if let Some(own) = own {
        // Read like any photo in the list, so that turned phone pictures come out right.
        let args = photo_args(own, Path::new("own.mp4"), true, 1, &job.output);
        execute(&tools.ffmpeg, &args, cancel, &job.control.pause, None, Some(work))?;
    }
    let still = own.map(|_| work.join("own.mp4"));
    let picture = still.as_deref().or(first.filter(|_| title.on_picture));
    if let Some(segment) = picture {
        let mut args = os(&["-hide_banner", "-loglevel", "error", "-y", "-ss", if own.is_some() { "0" } else { "0.5" }, "-i"]);
        args.push(segment.into());
        args.extend(os(&["-frames:v", "1", "background.png"]));
        execute(&tools.ffmpeg, &args, cancel, &job.control.pause, None, Some(work))?;
        // Darkened so that the text stays readable. Not with colorlevels: FFmpeg 9.1 crashes
        // in it on some processors under Windows.
        // The first picture already has the style; a photo of one's own gets it here.
        if let Some(style) = own.and_then(|_| job.style.filter()) {
            filters.push(style);
        }
        filters.push("format=yuv420p,drawbox=color=black@0.45:t=fill".to_string());
    }
    for (i, line) in lines.iter().enumerate() {
        std::fs::write(work.join(format!("line{i}.txt")), line).map_err(raw)?;
        filters.push(format!("drawtext=fontfile=font.ttf:textfile=line{i}.txt:expansion=none:fontcolor=white:fontsize={size}:x=(w-text_w)/2:y={:.0}",
            top + line_height * i as f64));
    }
    filters.push("setsar=1,fps=30,format=yuv420p".to_string());
    if job.fade {
        let (d, out) = fade_times(f64::from(TITLE_SECONDS));
        filters.push(format!("fade=t=in:st=0:d={d:.3}"));
        if job.blend.is_empty() {
            filters.push(format!("fade=t=out:st={out:.3}:d={d:.3}"));
        }
    }
    let mut args = os(&["-hide_banner", "-loglevel", "error", "-y"]);
    if picture.is_some() && work.join("background.png").is_file() {
        args.extend(os(&["-loop", "1", "-framerate", "30", "-i", "background.png"]));
    } else {
        args.extend(os(&["-f", "lavfi", "-i", &format!("color=c=black:s={w}x{h}:r=30")]));
    }
    args.extend(os(&["-f", "lavfi", "-i", "anullsrc=channel_layout=stereo:sample_rate=44100", "-vf", &filters.join(",")]));
    args.extend(os(&["-map", "0:v:0", "-map", "1:a:0"]));
    args.extend(job.output.video_codec());
    args.extend(os(&["-r", "30", "-c:a", "aac", "-b:a", "128k", "-t", &TITLE_SECONDS.to_string(), "title.mp4"]));
    if !job.blend.is_empty() {
        cuttable(&mut args);
    }
    if let Some(encoder) = encoder {
        args = with_encoder(&args, &job.output, encoder);
    }
    execute(&tools.ffmpeg, &args, cancel, &job.control.pause, encoder.map(|_| STALL), Some(work))?;
    let target = work.join("title.mp4");
    if !has_content(&target) {
        return Err(raw("FFmpeg"));
    }
    Ok(target)
}

/// A short sample of the video: the title and the start of the first two files, made the same
/// way as the real video. It stays in the temp folder.
pub fn sample(job: &Job, tools: &Tools, cancel: &AtomicBool) -> Result<PathBuf, Msg> {
    let folder = job.temp.join("sample");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|e| Msg::Raw(e.to_string()))?;
    let mut job = job.clone();
    job.sources.truncate(2);
    job.destination = folder.clone();
    job.combine = true;
    job.limit = Some(4.0);
    job.control = Default::default();
    let work = job.temp.join(random_id());
    // A file that cannot be read is left out of the sample without asking.
    let send = |event| {
        if let Event::Ask { reply, .. } = event {
            let _ = reply.send(Answer::Skip);
        }
    };
    let mut gpu = Gpu { on: false, failed_in_a_row: 0, encoder: None };
    let result = combine(&job, tools, &work, &mut gpu, cancel, &send);
    let _ = std::fs::remove_dir_all(&work);
    match result {
        Ok((target, _, _)) => Ok(target),
        Err(Failure::Message(e)) => Err(explain(e)),
        Err(Failure::Cancelled) => Err(Msg::CopyCancelled),
    }
}

#[cfg(test)]
mod advice {
    use super::recommended;

    #[test]
    fn follows_the_material() {
        assert_eq!(recommended(&[]), None);
        assert_eq!(recommended(&[(false, 1920, 1080), (true, 4032, 3024)]), Some((1920, 1080)));
        assert_eq!(recommended(&[(false, 3840, 2160)]), Some((3840, 2160)));
        assert_eq!(recommended(&[(false, 2560, 1440)]), Some((2560, 1440)));
        assert_eq!(recommended(&[(false, 640, 360)]), Some((1280, 720)));
        assert_eq!(recommended(&[(false, 1080, 1920), (false, 1080, 1920), (false, 1920, 1080)]), Some((1080, 1920)));
        assert_eq!(recommended(&[(true, 4032, 3024)]), Some((3840, 2160)));
    }
}

#[cfg(test)]
mod date_names {
    #[test]
    fn dates_and_camera_numbers_are_read_from_names() {
        let read = |name: &str| super::date_from_name(name).map(|(date, time)| (date.format("%Y-%m-%d %H:%M:%S").to_string(), time));
        assert_eq!(read("PXL_20261228_190805123"), Some(("2026-12-28 19:08:05".into(), true)));
        assert_eq!(read("IMG-20261228-WA0001"), Some(("2026-12-28 12:00:00".into(), false)));
        assert_eq!(read("DSC01234"), None);
        assert_eq!(super::numbered(std::path::Path::new("DSC_0042.jpg")), Some(("dsc_".into(), 42)));
    }
}
