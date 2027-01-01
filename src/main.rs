//! MomentReel Web: a small server with one page, around the conversion of MomentReel.

use chrono::{DateTime, Local};
use momentreel_web::convert::{self, Answer, Event, Job, Output, Quality, Tools};
use momentreel_web::i18n::{Lang, Msg};
use momentreel_web::photo;
use momentreel_web::tunes;
use serde_json::{json, Value};
use std::collections::hash_map::DefaultHasher;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};
use tiny_http::{Header, Method, Request, Response, Server};

const PAGE: &str = include_str!("../web/index.html");
const LOGO: &[u8] = include_bytes!("../web/icon.svg");
const TOUCH_ICON: &[u8] = include_bytes!("../web/icon.png");

#[derive(Default)]
struct Progress {
    running: bool,
    // Kept as messages, so every viewer reads them in their own language.
    status: Option<Status>,
    encoder: Option<Msg>,
    done: usize,
    total: usize,
    log: Vec<Msg>,
    /// A file failed and the user has to choose what happens.
    question: Option<(Msg, Sender<Answer>)>,
    /// The short demo, once it has been made.
    demo: Option<PathBuf>,
}

struct App {
    data: PathBuf,
    /// A folder of the server to pick files from; only ever read.
    media: PathBuf,
    tools: Tools,
    password: Option<String>,
    progress: Mutex<Progress>,
    cancel: Mutex<Arc<AtomicBool>>,
}

enum Status {
    Message(Msg),
    Finished { ok: usize, failed: usize, cancelled: bool },
}

impl Status {
    fn text(&self, lang: Lang) -> String {
        match self {
            Status::Message(m) => m.text(lang),
            Status::Finished { ok, failed, cancelled } => outcome(lang, *ok, *failed, *cancelled),
        }
    }
}

/// Dutch or English, as the page asks for it.
fn pick<'a>(lang: Lang, nl: &'a str, en: &'a str) -> &'a str {
    if lang == Lang::En { en } else { nl }
}

/// An error for the person using the page: status code, Dutch and English.
type Fail = (u16, String, String);
type Reply = Result<(), Fail>;

fn main() {
    let data = PathBuf::from(std::env::var("DATA_DIR").unwrap_or_else(|_| "/data".into()));
    let _ = fs::remove_dir_all(data.join("temp"));
    let _ = fs::remove_dir_all(data.join("previews"));
    for folder in ["uploads", "music", "results", "temp", "previews"] {
        if let Err(e) = fs::create_dir_all(data.join(folder)) {
            eprintln!("Cannot make {folder} in {}: {e}", data.display());
            std::process::exit(1);
        }
    }
    let tool = |variable: &str, name: &str| {
        std::env::var(variable).map(PathBuf::from).unwrap_or_else(|_| {
            let jellyfin = Path::new("/usr/lib/jellyfin-ffmpeg").join(name);
            if jellyfin.exists() { jellyfin } else { name.into() }
        })
    };
    let tools = Tools { ffmpeg: tool("FFMPEG", "ffmpeg"), ffprobe: Some(tool("FFPROBE", "ffprobe")) };
    let password = std::env::var("MOMENTREEL_PASSWORD").ok().filter(|p| !p.is_empty());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let server = match Server::http(format!("0.0.0.0:{port}")) {
        Ok(server) => server,
        Err(e) => {
            eprintln!("Cannot listen on port {port}: {e}");
            std::process::exit(1);
        }
    };
    println!("MomentReel Web on port {port}");
    check_card(&tools.ffmpeg);
    let media = PathBuf::from(std::env::var("MEDIA_DIR").unwrap_or_else(|_| "/media".into()));
    let app = Arc::new(App { data, media, tools, password, progress: Default::default(), cancel: Default::default() });
    for request in server.incoming_requests() {
        let app = app.clone();
        std::thread::spawn(move || handle(&app, request));
    }
}

/// Says in the container log whether Quick Sync works, and if not, everything FFmpeg has to say.
fn check_card(ffmpeg: &Path) {
    if !Path::new("/dev/dri").exists() {
        println!("Graphics card: /dev/dri is not passed to the container, the processor makes the videos.");
        return;
    }
    let out = Command::new(ffmpeg).args(["-hide_banner", "-loglevel", "verbose", "-f", "lavfi", "-i", "color=c=gray:s=480x480:r=30:d=1",
        "-c:v", "h264_qsv", "-profile:v", "baseline", "-level", "30", "-bf", "0", "-pix_fmt", "nv12", "-f", "null", "-"]).output();
    match out {
        Ok(o) if o.status.success() => println!("Graphics card: Quick Sync works."),
        Ok(o) => println!("Graphics card: Quick Sync does not work.\n{}", String::from_utf8_lossy(&o.stderr)),
        Err(e) => println!("Graphics card: FFmpeg does not start: {e}"),
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("plain header")
}

fn text(request: Request, code: u16, kind: &str, body: String) {
    let _ = request.respond(Response::from_string(body).with_status_code(code)
        .with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "no-store"))
        .with_header(header("X-Content-Type-Options", "nosniff")));
}

fn picture(request: Request, kind: &str, bytes: &'static [u8]) {
    let _ = request.respond(Response::from_data(bytes).with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "max-age=86400")));
}

fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { SET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn query(url: &str, name: &str) -> String {
    url.split_once('?').map_or("", |(_, q)| q).split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map_or_else(String::new, |(_, value)| percent_decode(value))
}

/// A plain file name from the browser, without folders or control characters.
fn safe_name(name: &str) -> Option<String> {
    let last = name.rsplit(['/', '\\']).next()?;
    let clean: String = last.chars().filter(|c| !c.is_control()).collect();
    let extension = Path::new(&clean).extension()?.to_str()?.to_owned();
    let stem: String = Path::new(&clean).file_stem()?.to_str()?.chars().take(60).collect();
    (!stem.is_empty() && !clean.starts_with('.')).then(|| format!("{stem}.{extension}"))
}

fn safe_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

fn handle(app: &Arc<App>, mut request: Request) {
    if let Some(password) = &app.password {
        let wanted = format!("Basic {}", base64(format!("momentreel:{password}").as_bytes()));
        if !request.headers().iter().any(|h| h.field.equiv("Authorization") && h.value.as_str() == wanted) {
            // Slows down guessing a little.
            if request.headers().iter().any(|h| h.field.equiv("Authorization")) {
                std::thread::sleep(Duration::from_secs(1));
            }
            let response = Response::from_string("Inloggen nodig / Login required").with_status_code(401)
                .with_header(header("WWW-Authenticate", "Basic realm=\"MomentReel\", charset=\"UTF-8\""));
            let _ = request.respond(response);
            return;
        }
    }
    let url = request.url().to_owned();
    let path = url.split('?').next().unwrap_or("/").to_owned();
    let lang = if query(&url, "lang") == "en" { Lang::En } else { Lang::Nl };
    match (request.method().clone(), path.as_str()) {
        (Method::Get, "/") => text(request, 200, "text/html; charset=utf-8", PAGE.into()),
        (Method::Get, "/icon.svg") => picture(request, "image/svg+xml", LOGO),
        (Method::Get, "/icon.png" | "/apple-touch-icon.png") => picture(request, "image/png", TOUCH_ICON),
        (Method::Get, "/api/state") => {
            let body = state(app, lang).to_string();
            text(request, 200, "application/json", body);
        }
        (Method::Get, "/api/browse") => match browse(app, &query(&url, "dir"), Kind::from(&query(&url, "kind")), &query(&url, "q")) {
            Ok(body) => text(request, 200, "application/json", body.to_string()),
            Err((code, nl, en)) => text(request, code, "application/json", json!({ "error": pick(lang, &nl, &en) }).to_string()),
        },
        (Method::Get, "/api/thumb") => thumb(app, request, &query(&url, "id")),
        (Method::Get, "/api/music-file") => {
            let file = music_file(app);
            let name = file.as_ref().map_or_else(String::new, |f| convert::file_name(f));
            send_video(request, file, &name, true);
        }
        (Method::Get, "/api/source") => source(app, request, &query(&url, "id")),
        (Method::Get, "/api/preview") => preview(app, request, &query(&url, "path")),
        (Method::Get, "/api/download") => download(app, request, &query(&url, "name"), query(&url, "inline") == "1"),
        (Method::Get, "/api/demo") => {
            let demo = app.progress.lock().unwrap().demo.clone();
            send_video(request, demo, "demo.mp4", true);
        }
        (Method::Post, _) => {
            // Other websites cannot send this header without permission, which is never given.
            if !request.headers().iter().any(|h| h.field.equiv("X-MomentReel")) {
                return text(request, 403, "text/plain", pick(lang, "Niet toegestaan", "Not allowed").into());
            }
            let result = post(app, &mut request, &path, &url);
            match result {
                Ok(()) => text(request, 200, "application/json", "{}".into()),
                Err((code, nl, en)) => text(request, code, "application/json", json!({ "error": pick(lang, &nl, &en) }).to_string()),
            }
        }
        _ => text(request, 404, "text/plain", pick(lang, "Niet gevonden", "Not found").into()),
    }
}

fn fail(code: u16, nl: &str, en: &str) -> Fail {
    (code, nl.into(), en.into())
}

fn wrong(nl: &str, en: &str) -> Fail {
    fail(400, nl, en)
}

fn broken(e: io::Error) -> Fail {
    (500, format!("Opslaan op de server lukt niet: {e}"), format!("Saving on the server failed: {e}"))
}

/// Saves the body of a request, and nothing when the upload broke off.
fn receive(app: &App, request: &mut Request, target: &Path) -> Reply {
    let expected = request.body_length();
    let partial = app.data.join("temp").join(format!("{}.upload", convert::random_id()));
    let written = File::create(&partial).and_then(|mut file| io::copy(request.as_reader(), &mut file));
    let result = match written {
        Ok(n) if expected.is_none_or(|e| e as u64 == n) && n > 0 => fs::rename(&partial, target).map_err(broken),
        Ok(_) => Err(wrong("Het uploaden is niet afgemaakt.", "The upload was not finished.")),
        Err(e) => Err(broken(e)),
    };
    let _ = fs::remove_file(&partial);
    result
}

fn idle(app: &App) -> Reply {
    if app.progress.lock().unwrap().running {
        return Err(fail(409, "Er wordt al een video gemaakt. Wacht tot die klaar is.", "A video is being made. Wait until it is done."));
    }
    Ok(())
}

fn post(app: &Arc<App>, request: &mut Request, path: &str, url: &str) -> Reply {
    match path {
        "/api/upload" => {
            let name = safe_name(&query(url, "name")).ok_or_else(|| wrong("Deze bestandsnaam kan niet worden gebruikt.", "This file name is not possible."))?;
            if !convert::is_video(Path::new(&name)) && !convert::is_photo(Path::new(&name)) {
                return Err(wrong("Dit soort bestand wordt niet ondersteund. Kies een video of foto (JPG, PNG, WEBP, BMP).", "This kind of file is not supported. Choose a video or photo (JPG, PNG, WEBP, BMP)."));
            }
            let folder = app.data.join("uploads").join(convert::random_id());
            fs::create_dir_all(&folder).map_err(broken)?;
            let target = folder.join(&name);
            if let Err(e) = receive(app, request, &target) {
                let _ = fs::remove_dir_all(&folder);
                return Err(e);
            }
            record(app, &folder, &target, query(url, "modified").parse().ok())
        }
        "/api/add" => add_local(app, &query(url, "path")),
        "/api/add-music" => {
            idle(app)?;
            let source = in_media(app, &query(url, "path")).filter(|p| p.is_file() && is_music(p)).ok_or_else(unknown)?;
            let name = safe_name(&convert::file_name(&source)).ok_or_else(unknown)?;
            clear_folder(&app.data.join("music"))?;
            symlink(&source, &app.data.join("music").join(name)).map_err(broken)
        }
        "/api/music" => {
            idle(app)?;
            let name = safe_name(&query(url, "name")).ok_or_else(|| wrong("Deze bestandsnaam kan niet worden gebruikt.", "This file name is not possible."))?;
            if !is_music(Path::new(&name)) {
                return Err(wrong("Dit soort muziekbestand wordt niet ondersteund.", "This kind of music file is not supported."));
            }
            clear_folder(&app.data.join("music"))?;
            receive(app, request, &app.data.join("music").join(name))
        }
        "/api/tune" => {
            idle(app)?;
            let index = query(url, "id").parse::<usize>().ok().filter(|i| *i < tunes::TUNES.len()).ok_or_else(unknown)?;
            let made = tunes::file(&app.data.join("tunes"), index, query(url, "lang") == "en").map_err(broken)?;
            clear_folder(&app.data.join("music"))?;
            symlink(&made, &app.data.join("music").join(made.file_name().unwrap_or_default())).map_err(broken)
        }
        "/api/title-picture" => {
            idle(app)?;
            let name = safe_name(&query(url, "name")).filter(|n| convert::is_photo(Path::new(n)))
                .ok_or_else(|| wrong("Kies een foto (JPG, PNG, WEBP of BMP).", "Choose a photo (JPG, PNG, WEBP or BMP)."))?;
            clear_folder(&app.data.join("title"))?;
            receive(app, request, &app.data.join("title").join(name))
        }
        "/api/remove-title-picture" => {
            idle(app)?;
            clear_folder(&app.data.join("title"))
        }
        "/api/remove-music" => {
            idle(app)?;
            clear_folder(&app.data.join("music"))
        }
        "/api/delete" => {
            idle(app)?;
            let id = query(url, "id");
            if !safe_id(&id) {
                return Err(wrong("Onbekend bestand.", "Unknown file."));
            }
            fs::remove_dir_all(app.data.join("uploads").join(id)).map_err(broken)
        }
        "/api/clear" => {
            idle(app)?;
            clear_folder(&app.data.join("uploads"))?;
            clear_folder(&app.data.join("music"))
        }
        // A fresh start: the list, the music and the report of the last video. Made videos stay.
        "/api/new" => {
            idle(app)?;
            clear_folder(&app.data.join("uploads"))?;
            clear_folder(&app.data.join("music"))?;
            clear_folder(&app.data.join("title"))?;
            *app.progress.lock().unwrap() = Progress::default();
            Ok(())
        }
        "/api/delete-result" => {
            let file = result_file(app, &query(url, "name")).ok_or_else(|| wrong("Onbekend bestand.", "Unknown file."))?;
            fs::remove_file(file).map_err(broken)
        }
        "/api/make" => {
            let mut body = String::new();
            request.as_reader().take(1 << 20).read_to_string(&mut body).map_err(broken)?;
            let wanted: Value = serde_json::from_str(&body).map_err(|_| wrong("Onleesbare opdracht.", "Unreadable request."))?;
            make(app, &wanted)
        }
        "/api/stop" => {
            app.cancel.lock().unwrap().store(true, Ordering::SeqCst);
            // Dropping the question stops a job that waits for an answer.
            app.progress.lock().unwrap().question = None;
            Ok(())
        }
        "/api/answer" => {
            let answer = match query(url, "a").as_str() {
                "skip" => Answer::Skip,
                "skipall" => Answer::SkipAll,
                _ => Answer::Stop,
            };
            if let Some((_, reply)) = app.progress.lock().unwrap().question.take() {
                let _ = reply.send(answer);
            }
            Ok(())
        }
        _ => Err(fail(404, "Niet gevonden", "Not found")),
    }
}

fn unknown() -> Fail {
    wrong("Onbekend bestand.", "Unknown file.")
}

fn is_music(file: &Path) -> bool {
    file.extension().and_then(|e| e.to_str()).is_some_and(|e| convert::MUSIC_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

#[cfg(unix)]
fn symlink(source: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(source, link)
}

#[cfg(not(unix))]
fn symlink(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::other("only on Linux"))
}

/// The real place of a path inside the media folder. Nothing outside it, also not by way
/// of "..", a full path or a link.
fn inside(root: &Path, relative: &str) -> Option<PathBuf> {
    if relative.split('/').any(|part| part.starts_with('.')) || Path::new(relative).is_absolute() {
        return None;
    }
    let root = root.canonicalize().ok()?;
    root.join(relative).canonicalize().ok().filter(|p| p.starts_with(&root))
}

fn in_media(app: &App, relative: &str) -> Option<PathBuf> {
    inside(&app.media, relative)
}

/// Most files in one answer, and most entries looked at while searching.
const MOST_FILES: usize = 5000;
const MOST_SEEN: usize = 100_000;

struct Found {
    folders: Vec<String>,
    /// Name, size and time of last change in seconds.
    files: Vec<(String, u64, u64)>,
    more: bool,
}

/// What the chooser shows.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Media,
    Videos,
    Photos,
    Music,
}

impl Kind {
    fn from(word: &str) -> Kind {
        match word {
            "video" => Kind::Videos,
            "photo" => Kind::Photos,
            "music" => Kind::Music,
            _ => Kind::Media,
        }
    }

    fn takes(self, file: &Path) -> bool {
        match self {
            Kind::Media => convert::is_video(file) || convert::is_photo(file),
            Kind::Videos => convert::is_video(file),
            Kind::Photos => convert::is_photo(file),
            Kind::Music => is_music(file),
        }
    }
}

/// The folders and usable files of a folder. With search words, the files of that folder and
/// everything below it whose path has all the words.
fn look(root: &Path, dir: &str, kind: Kind, search: &str) -> Option<Found> {
    let root = root.canonicalize().ok()?;
    let start = inside(&root, dir).filter(|p| p.is_dir())?;
    let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
    let mut found = Found { folders: Vec::new(), files: Vec::new(), more: false };
    let mut todo = vec![(start, String::new(), 0)];
    let mut seen = 0;
    while let Some((folder, prefix, depth)) = todo.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            seen += 1;
            if seen > MOST_SEEN || found.files.len() >= MOST_FILES {
                found.more = true;
                todo.clear();
                break;
            }
            let Ok(name) = entry.file_name().into_string() else { continue };
            // Hidden files and the folders that NAS systems keep for themselves.
            if name.starts_with(['.', '@', '#']) {
                continue;
            }
            // Only a link can lead outside the media folder.
            let link = entry.file_type().is_ok_and(|t| t.is_symlink());
            let real = if link { entry.path().canonicalize().ok().filter(|p| p.starts_with(&root)) } else { Some(entry.path()) };
            let Some(real) = real else { continue };
            let Ok(meta) = real.metadata() else { continue };
            let shown = format!("{prefix}{name}");
            if meta.is_dir() {
                if words.is_empty() {
                    found.folders.push(shown);
                } else if depth < 12 {
                    todo.push((real, format!("{shown}/"), depth + 1));
                }
            } else if kind.takes(&real)
                && words.iter().all(|w| shown.to_lowercase().contains(w))
            {
                let time = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
                found.files.push((shown, meta.len(), time));
            }
        }
    }
    found.folders.sort_by_key(|n| n.to_lowercase());
    found.files.sort_by_key(|f| f.0.to_lowercase());
    Some(found)
}

fn browse(app: &App, dir: &str, kind: Kind, search: &str) -> Result<Value, Fail> {
    let found = look(&app.media, dir, kind, search).ok_or_else(|| wrong("Deze map bestaat niet.", "This folder does not exist."))?;
    Ok(json!({ "folders": found.folders, "more": found.more,
               "files": found.files.into_iter().map(|(name, size, time)| json!({ "name": name, "size": size, "time": time })).collect::<Vec<_>>() }))
}

/// A small picture of a file in the media folder, kept until the next start.
fn preview(app: &App, request: Request, relative: &str) {
    let Some(source) = in_media(app, relative).filter(|p| p.is_file() && (convert::is_video(p) || convert::is_photo(p))) else {
        return text(request, 404, "text/plain", String::new());
    };
    let mut hasher = DefaultHasher::new();
    (&source, source.metadata().and_then(|m| m.modified()).ok()).hash(&mut hasher);
    picture_of(app, request, &source, &app.data.join("previews").join(format!("{:016x}.jpg", hasher.finish())));
}

/// Puts a file of the media folder in the list: as a link, so nothing is copied.
fn add_local(app: &App, relative: &str) -> Reply {
    let source = in_media(app, relative).filter(|p| p.is_file() && (convert::is_video(p) || convert::is_photo(p))).ok_or_else(unknown)?;
    let uploads = app.data.join("uploads");
    let listed = fs::read_dir(&uploads).map_err(broken)?.flatten()
        .filter_map(|e| upload(app, e.file_name().to_str()?))
        .any(|file| fs::read_link(file).is_ok_and(|target| target == source));
    if listed {
        return Ok(());
    }
    let name = safe_name(&convert::file_name(&source)).ok_or_else(unknown)?;
    let folder = uploads.join(convert::random_id());
    fs::create_dir_all(&folder).map_err(broken)?;
    let link = folder.join(name);
    if let Err(e) = symlink(&source, &link) {
        let _ = fs::remove_dir_all(&folder);
        return Err(broken(e));
    }
    let modified = source.metadata().and_then(|m| m.modified()).ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64);
    record(app, &folder, &link, modified)
}

/// Writes down when the file was made and how that is known. The date goes last: it marks
/// the upload as complete.
fn record(app: &App, folder: &Path, file: &Path, modified_ms: Option<i64>) -> Reply {
    let (date, source) = taken(app, file, modified_ms);
    fs::write(folder.join(".source"), source).map_err(broken)?;
    fs::write(folder.join(".date"), date).map_err(broken)
}

fn clear_folder(folder: &Path) -> Reply {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder).map_err(broken)
}

/// When a picture was taken or a video recorded: from the file itself, else from its name,
/// else from the browser. The second value says which of these it was.
fn taken(app: &App, file: &Path, modified_ms: Option<i64>) -> (String, &'static str) {
    const SHAPE: &str = "%Y-%m-%d %H:%M:%S";
    if convert::is_photo(file) {
        if let Some(t) = photo::exif(file).taken.filter(|t| t.len() == 19 && t.is_ascii() && !t.starts_with("0000")) {
            return (format!("{}-{}-{}", &t[..4], &t[5..7], &t[8..]), "camera");
        }
    } else if let Some(ffprobe) = &app.tools.ffprobe {
        let out = Command::new(ffprobe).args(["-v", "error", "-show_entries", "format_tags=creation_time", "-of", "csv=p=0"]).arg(file).output();
        if let Some(date) = out.ok().and_then(|o| DateTime::parse_from_rfc3339(String::from_utf8_lossy(&o.stdout).trim()).ok()) {
            // Before 1995 means the clock of the camera was never set.
            let date = date.with_timezone(&Local);
            if date.format("%Y").to_string().as_str() >= "1995" {
                return (date.format(SHAPE).to_string(), "camera");
            }
        }
    }
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    if let Some((date, with_time)) = convert::date_from_name(&stem) {
        return (date.format(SHAPE).to_string(), if with_time { "name" } else { "day" });
    }
    let date = modified_ms.and_then(DateTime::from_timestamp_millis).map(|d| d.with_timezone(&Local)).unwrap_or_else(Local::now);
    (date.format(SHAPE).to_string(), "file")
}

/// The uploaded file in the folder with this id.
fn upload(app: &App, id: &str) -> Option<PathBuf> {
    if !safe_id(id) {
        return None;
    }
    fs::read_dir(app.data.join("uploads").join(id)).ok()?.flatten().map(|e| e.path())
        // Names with a leading dot are our own, such as the thumbnail.
        .find(|p| !convert::file_name(p).starts_with('.') && (convert::is_video(p) || convert::is_photo(p)))
}

fn result_file(app: &App, name: &str) -> Option<PathBuf> {
    let plain = !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\']);
    Some(app.data.join("results").join(name)).filter(|p| plain && p.is_file())
}

/// Width and height of an upload, asked once and remembered beside it.
fn dimensions(app: &App, folder: &Path, file: &Path) -> Option<(u32, u32)> {
    let known = folder.join(".dimensions");
    let text = fs::read_to_string(&known).unwrap_or_else(|_| {
        let text = convert::dimensions(&app.tools, file).map_or_else(String::new, |(w, h)| format!("{w} {h}"));
        let _ = fs::write(&known, &text);
        text
    });
    let (w, h) = text.split_once(' ')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// A file without any date of its own goes next to the file of the same camera series
/// with the nearest number.
fn estimate_by_number(files: &mut [Value]) {
    let series = |f: &Value| convert::numbered(Path::new(f["name"].as_str().unwrap_or_default()));
    let known: Vec<(String, i64, Value)> = files.iter()
        .filter(|f| matches!(f["source"].as_str(), Some("camera" | "name")))
        .filter_map(|f| series(f).map(|(name, number)| (name, number, f["date"].clone())))
        .collect();
    for file in files.iter_mut().filter(|f| f["source"] == "file") {
        let Some((name, number)) = series(file) else { continue };
        let near = known.iter().filter(|(n, at, _)| *n == name && (at - number).abs() <= 200).min_by_key(|(_, at, _)| (at - number).abs());
        if let Some((_, _, date)) = near {
            file["date"] = date.clone();
            file["source"] = json!("number");
        }
    }
}

fn state(app: &App, lang: Lang) -> Value {
    let mut measured = Vec::new();
    let mut files: Vec<Value> = fs::read_dir(app.data.join("uploads")).into_iter().flatten().flatten().filter_map(|e| {
        let id = e.file_name().into_string().ok()?;
        let file = upload(app, &id)?;
        // The date is written last: without it the upload is still being handled.
        let date = fs::read_to_string(e.path().join(".date")).ok()?;
        let size = file.metadata().ok()?.len();
        let shape = dimensions(app, &e.path(), &file);
        if let Some((w, h)) = shape {
            measured.push((convert::is_photo(&file), w, h));
        }
        let source = fs::read_to_string(e.path().join(".source")).unwrap_or_default();
        Some(json!({ "source": source, "id": id, "name": convert::file_name(&file), "width": shape.map(|s| s.0), "height": shape.map(|s| s.1), "date": date, "size": size, "photo": convert::is_photo(&file), "local": file.is_symlink(),
            "seconds": if convert::is_photo(&file) { None } else { seconds_of(app, &e.path().join(".seconds"), &file) } }))
    }).collect();
    estimate_by_number(&mut files);
    let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_string();
    files.sort_by_cached_key(|f| (text(f, "date"), text(f, "name").to_lowercase()));
    let mut results: Vec<(u128, Value)> = fs::read_dir(app.data.join("results")).into_iter().flatten().flatten().filter_map(|e| {
        let meta = e.metadata().ok()?;
        let made = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis();
        Some((made, json!({ "name": e.file_name().into_string().ok()?, "size": meta.len() })))
    }).collect();
    results.sort_by_key(|r| std::cmp::Reverse(r.0));
    let music = fs::read_dir(app.data.join("music")).ok().and_then(|mut d| d.next()).and_then(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned());
    let p = app.progress.lock().unwrap();
    // Folders of the server mean nothing to the person using the page.
    let folder = format!("{}/", app.data.join("results").display());
    let log: Vec<String> = p.log.iter().map(|m| m.text(lang).replace(&folder, "")).collect();
    let failed = matches!(p.status, Some(Status::Finished { ok: 0, cancelled: false, .. }));
    // Only offered when a folder has been given to the container.
    let media = fs::read_dir(&app.media).is_ok_and(|d| d.flatten().any(|e| !e.file_name().to_string_lossy().starts_with(['.', '@', '#'])));
    // The place of the advised size in the list of sizes.
    let advice = convert::recommended(&measured).and_then(|size| convert::SIZES.iter().position(|s| *s == size));
    json!({
        "advice": advice,
        "media": media,
        "files": files,
        "results": results.into_iter().map(|r| r.1).collect::<Vec<_>>(),
        "music": music,
        "title_picture": title_picture(app).map(|f| convert::file_name(&f)),
        "music_seconds": music_file(app).and_then(|f| convert::length(&app.tools, &f)),
        "tunes": tunes::TUNES.iter().map(|t| if lang == Lang::En { t.name.1 } else { t.name.0 }).collect::<Vec<_>>(),
        "demo": p.demo.as_deref().map(convert::file_name),
        "job": { "running": p.running, "status": p.status.as_ref().map_or_else(String::new, |s| s.text(lang)),
                 "encoder": p.encoder.as_ref().map_or_else(String::new, |m| m.text(lang)), "failed": failed,
                 "done": p.done, "total": p.total, "log": log, "question": p.question.as_ref().map(|q| q.0.text(lang)) },
    })
}

/// What the page asks to change about one file; anything odd counts as unchanged.
fn edit_of(wanted: &Value) -> convert::Edit {
    let seconds = |name: &str| wanted[name].as_f64().filter(|s| s.is_finite() && *s > 0.0);
    convert::Edit {
        turns: (wanted["turns"].as_u64().unwrap_or(0) % 4) as u8,
        start: seconds("start").unwrap_or(0.0),
        end: seconds("end"),
        mirror: wanted["mirror"].as_bool().unwrap_or(false),
        tilt: wanted["tilt"].as_i64().unwrap_or(0).clamp((-convert::TILT).into(), convert::TILT.into()) as i8,
        light: wanted["light"].as_i64().unwrap_or(0).clamp(-1, 1) as i8,
        mute: wanted["mute"].as_bool().unwrap_or(false),
        speed: match wanted["speed"].as_f64() {
            Some(f) if f < 1.0 => convert::Speed::Slow,
            Some(f) if f > 1.0 => convert::Speed::Fast,
            _ => convert::Speed::Normal,
        },
    }
}

/// The file itself, to look at while changing it.
/// The chosen background music.
fn music_file(app: &App) -> Option<PathBuf> {
    fs::read_dir(app.data.join("music")).ok()?.next()?.ok().map(|e| e.path())
}

/// Length in seconds, asked once and remembered beside the file.
fn seconds_of(app: &App, known: &Path, file: &Path) -> Option<f64> {
    let text = fs::read_to_string(known).unwrap_or_else(|_| {
        let text = convert::length(&app.tools, file).map_or_else(String::new, |s| s.to_string());
        let _ = fs::write(known, &text);
        text
    });
    text.parse().ok()
}

fn source(app: &App, request: Request, id: &str) {
    let file = upload(app, id);
    let name = file.as_ref().and_then(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    send_video(request, file, &name, true);
}

/// The user's own picture behind the title.
fn title_picture(app: &App) -> Option<PathBuf> {
    fs::read_dir(app.data.join("title")).ok()?.next()?.ok().map(|e| e.path())
}

/// Where one file goes over into the next: within one moment they dissolve, after more than
/// six hours the picture goes through black first.
fn dissolves(app: &App, ids: &[&str]) -> Vec<bool> {
    let date = |id: &str| fs::read_to_string(app.data.join("uploads").join(id).join(".date")).ok()
        .and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d %H:%M:%S").ok());
    (0..ids.len()).map(|i| i > 0 && match (date(ids[i - 1]), date(ids[i])) {
        (Some(a), Some(b)) => (b - a).num_hours().abs() < 6,
        _ => true,
    }).collect()
}

fn make(app: &Arc<App>, wanted: &Value) -> Reply {
    let ids: Vec<&str> = wanted["ids"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let sources: Vec<PathBuf> = ids.iter().filter_map(|id| upload(app, id)).collect();
    if sources.is_empty() || sources.len() != ids.len() {
        return Err(wrong("Voeg eerst video's of foto's toe.", "First add videos or photos."));
    }
    let flag = |name: &str| wanted[name].as_bool().unwrap_or(false);
    let number = |name: &str, default: u64| wanted[name].as_u64().unwrap_or(default);
    let (width, height) = *convert::SIZES.get(number("format", 0) as usize).unwrap_or(&convert::SIZES[0]);
    let quality = match number("quality", 0) {
        1 => Quality::High,
        2 => Quality::Best,
        _ => Quality::Normal,
    };
    let music = fs::read_dir(app.data.join("music")).ok().and_then(|mut d| d.next()).and_then(|e| e.ok()).map(|e| convert::Music {
        path: e.path(),
        volume: number("music_volume", 40).min(100) as u32,
        video_volume: number("video_volume", 100).min(100) as u32,
        fade_in: wanted["music_fade_in"].as_bool().unwrap_or(true),
        fade_out: wanted["music_fade_out"].as_bool().unwrap_or(true),
        repeat: wanted["music_repeat"].as_bool().unwrap_or(true),
        duck: wanted["duck"].as_bool().unwrap_or(true),
    });
    let seconds = (number("seconds", convert::PHOTO_SECONDS.into()) as u32)
        .clamp(*convert::PHOTO_SECONDS_RANGE.start(), *convert::PHOTO_SECONDS_RANGE.end());
    let title = wanted["title"].as_str().unwrap_or("").trim().chars().take(convert::TITLE_LENGTH).collect::<String>();
    let combine = flag("combine");
    let director = wanted["director"].as_bool().unwrap_or(true);
    let job = Job {
        destination: app.data.join("results"),
        temp: app.data.join("temp"),
        fill: flag("fill"),
        combine,
        seconds: vec![seconds; sources.len()],
        music,
        output: Output { width, height, quality },
        control: Default::default(),
        gpu: flag("card"),
        encoders: if flag("card") { convert::CARD_ENCODERS.to_vec() } else { Vec::new() },
        card_fails_at: None,
        edits: ids.iter().map(|id| edit_of(&wanted["edits"][*id])).collect(),
        fade: flag("fade") || director,
        blend: if director && combine { dissolves(app, &ids) } else { Vec::new() },
        level: wanted["level"].as_bool().unwrap_or(true),
        style: convert::Style::from_key(wanted["style"].as_str().unwrap_or("")),
        motion: flag("lively"),
        title: (combine && !title.is_empty()).then(|| convert::Title { text: title, on_picture: flag("title_on_picture"), picture: title_picture(app) }),
        limit: None,
        sources,
    };
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut p = app.progress.lock().unwrap();
        if p.running {
            return Err(fail(409, "Er wordt al een video gemaakt.", "A video is already being made."));
        }
        let demo = flag("demo");
        let total = if demo { 0 } else { job.sources.len() + usize::from(combine) };
        *p = Progress { running: true, total, ..Default::default() };
        if demo {
            p.status = Some(Status::Message(Msg::MakingSample));
        } else if !job.gpu {
            p.encoder = Some(Msg::MadeByProcessor);
        }
        *app.cancel.lock().unwrap() = cancel.clone();
    }
    let app = app.clone();
    let load = number("load", 2);
    let demo = flag("demo");
    std::thread::spawn(move || {
        momentreel_web::platform::limit_load(load);
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if !demo {
                return convert::process(&job, &app.tools, &cancel, &|event| follow(&app, event));
            }
            let made = convert::sample(&job, &app.tools, &cancel);
            let mut p = app.progress.lock().unwrap();
            match made {
                Ok(file) => {
                    p.status = Some(Status::Message(Msg::SampleReady));
                    p.demo = Some(file);
                }
                Err(e) => p.status = Some(Status::Message(e)),
            }
        }));
        let mut p = app.progress.lock().unwrap();
        if run.is_err() {
            p.status = Some(Status::Message(Msg::Unexpected));
        }
        p.running = false;
        p.question = None;
    });
    Ok(())
}

fn follow(app: &App, event: Event) {
    let mut p = app.progress.lock().unwrap();
    match event {
        Event::Ask { name, reason, reply } => p.question = Some((Msg::AskSkip { name, reason: Box::new(reason) }, reply)),
        Event::Status(m) => p.status = Some(Status::Message(m)),
        Event::Encoder(m) => p.encoder = Some(m),
        Event::Log(m) => {
            println!("{}", m.text(Lang::Nl));
            p.log.push(m);
        }
        Event::Progress(n) => p.done = n,
        Event::Finished { ok, failed, cancelled } => p.status = Some(Status::Finished { ok, failed, cancelled }),
    }
}

/// The last line about a job, in words that say what to do next.
fn outcome(lang: Lang, ok: usize, failed: usize, cancelled: bool) -> String {
    let t = |nl: &str, en: &str| pick(lang, nl, en).to_owned();
    match (cancelled, ok, failed) {
        (true, 0, _) => t("Gestopt. Er is niets opgeslagen.", "Stopped. Nothing was saved."),
        (true, ..) => t(&format!("Gestopt. Wat al klaar was ({ok}) staat bij Downloaden."), &format!("Stopped. What was done ({ok}) is under Download.")),
        (false, 0, _) => t("Niet gelukt. Kijk bij Meldingen waarom.", "That did not work. See Messages for the reason."),
        (false, _, 0) => t("Klaar! Je kunt hieronder afspelen of downloaden.", "Done! You can play or download it below."),
        _ => t(&format!("Klaar, maar {failed} niet gelukt. Kijk bij Meldingen."), &format!("Done, but {failed} failed. See Messages.")),
    }
}

fn thumb(app: &App, request: Request, id: &str) {
    let Some(source) = upload(app, id) else { return text(request, 404, "text/plain", String::new()) };
    picture_of(app, request, &source, &source.with_file_name(".thumb.jpg"));
}

fn picture_of(app: &App, request: Request, source: &Path, target: &Path) {
    if !target.exists() {
        let partial = app.data.join("temp").join(format!("{}.jpg", convert::random_id()));
        let made = Command::new(&app.tools.ffmpeg).args(["-hide_banner", "-loglevel", "error", "-y", "-i"]).arg(source)
            .args(["-frames:v", "1", "-vf", "scale=160:160:force_original_aspect_ratio=increase,crop=160:160"]).arg(&partial).status();
        if made.is_ok_and(|s| s.success()) {
            let _ = fs::rename(&partial, target);
        }
        let _ = fs::remove_file(&partial);
    }
    match File::open(target) {
        Ok(file) => {
            let _ = request.respond(Response::from_file(file).with_header(header("Content-Type", "image/jpeg"))
                .with_header(header("Cache-Control", "max-age=86400")));
        }
        Err(_) => text(request, 404, "text/plain", String::new()),
    }
}

/// "bytes=a-b" as first and last byte of a file of this length.
fn byte_range(range: &str, length: u64) -> Option<(u64, u64)> {
    let (first, last) = range.strip_prefix("bytes=")?.split_once('-')?;
    let end = length.checked_sub(1)?;
    let (first, last) = if first.is_empty() {
        (length.saturating_sub(last.parse().ok()?), end)
    } else {
        (first.parse().ok()?, if last.is_empty() { end } else { last.parse::<u64>().ok()?.min(end) })
    };
    (first <= last).then_some((first, last))
}

/// By the name; only pictures and videos are ever sent.
fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "mov" => "video/quicktime",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "m4a" | "aac" => "audio/mp4",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "webm" => "video/webm",
        _ => "video/mp4",
    }
}

/// Sends a result. Phones only play a video when parts of it can be asked for.
fn download(app: &App, request: Request, name: &str, inline: bool) {
    send_video(request, result_file(app, name), name, inline);
}

fn send_video(request: Request, file: Option<PathBuf>, name: &str, inline: bool) {
    let opened = file.and_then(|p| File::open(p).ok());
    let Some((mut file, length)) = opened.and_then(|f| f.metadata().ok().map(|m| (f, m.len()))) else {
        return text(request, 404, "text/plain", "Niet gevonden".into());
    };
    let range = request.headers().iter().find(|h| h.field.equiv("Range")).and_then(|h| byte_range(h.value.as_str(), length));
    let (code, first, count) = range.map_or((200, 0, length), |(a, b)| (206, a, b - a + 1));
    if file.seek(SeekFrom::Start(first)).is_err() {
        return text(request, 500, "text/plain", String::new());
    }
    let how = if inline { "inline" } else { "attachment" };
    let mut headers = vec![
        header("Content-Type", content_type(name)),
        header("X-Content-Type-Options", "nosniff"),
        header("Accept-Ranges", "bytes"),
        header("Content-Disposition", &format!("{how}; filename*=UTF-8''{}", percent_encode(name))),
    ];
    if code == 206 {
        headers.push(header("Content-Range", &format!("bytes {first}-{}/{length}", first + count - 1)));
    }
    let response = Response::new(code.into(), headers, file.take(count), Some(count as usize), None)
        .with_chunked_threshold(usize::MAX);
    let _ = request.respond(response);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_the_browser_stay_inside_their_folder() {
        assert_eq!(safe_name("../../etc/a.mp4").as_deref(), Some("a.mp4"));
        assert_eq!(safe_name("C:\\x\\foto é.JPG").as_deref(), Some("foto é.JPG"));
        assert_eq!(safe_name(".."), None);
        assert_eq!(safe_name(".date"), None);
        assert!(!safe_id("../../../../../../../../../../.."));
    }

    #[test]
    fn parts_of_a_file_can_be_asked_for() {
        assert_eq!(byte_range("bytes=0-1", 10), Some((0, 1)));
        assert_eq!(byte_range("bytes=5-", 10), Some((5, 9)));
        assert_eq!(byte_range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(byte_range("bytes=10-", 10), None);
    }

    #[cfg(unix)]
    #[test]
    fn nothing_outside_the_media_folder_can_be_picked() {
        let base = std::env::temp_dir().join(format!("momentreel-{}", convert::random_id()));
        let root = base.join("media");
        fs::create_dir_all(root.join("holiday")).unwrap();
        fs::write(base.join("secret.mp4"), "x").unwrap();
        symlink(&base.join("secret.mp4"), &root.join("way-out.mp4")).unwrap();
        assert!(inside(&root, "holiday").is_some());
        assert!(inside(&root, "").is_some());
        for bad in ["../secret.mp4", "holiday/../../secret.mp4", "/etc/passwd", "way-out.mp4", ".hidden"] {
            assert_eq!(inside(&root, bad), None, "{bad}");
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn searching_looks_in_every_folder_below() {
        let root = std::env::temp_dir().join(format!("momentreel-{}", convert::random_id()));
        fs::create_dir_all(root.join("2026/Summer")).unwrap();
        for name in ["a.mp4", "2026/Summer/Beach.JPG", "2026/Summer/notes.txt"] {
            fs::write(root.join(name), "x").unwrap();
        }
        let here = look(&root, "", Kind::Media, "").unwrap();
        assert_eq!((here.folders, here.files.len()), (vec!["2026".to_string()], 1));
        let found = look(&root, "", Kind::Media, "summer beach").unwrap();
        assert_eq!(found.files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["2026/Summer/Beach.JPG"]);
        assert!(look(&root, "..", Kind::Media, "").is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn password_header_is_encoded_like_the_browser_does() {
        assert_eq!(base64(b"momentreel:ab"), "bW9tZW50cmVlbDphYg==");
    }
}
