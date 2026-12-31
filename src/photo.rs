//! The little that is needed from the EXIF block of a JPEG photo: when it was taken and
//! which way up it has to be shown.

use std::io::Read;
use std::path::Path;

#[derive(Debug, Default, PartialEq)]
pub struct Exif {
    /// 1 to 8 as defined by EXIF; 1 is upright.
    pub orientation: u16,
    /// "2026:12:28 19:08:00", in the camera's local time.
    pub taken: Option<String>,
}

pub fn exif(path: &Path) -> Exif {
    let mut data = Vec::new();
    // The EXIF block sits at the start of the file.
    let read = std::fs::File::open(path).and_then(|f| f.take(256 * 1024).read_to_end(&mut data));
    let mut found = read.ok().and_then(|_| parse(&data)).unwrap_or_default();
    if !(1..=8).contains(&found.orientation) {
        found.orientation = 1;
    }
    found
}

fn parse(jpeg: &[u8]) -> Option<Exif> {
    if !jpeg.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut at = 2;
    loop {
        let head = jpeg.get(at..at + 4)?;
        if head[0] != 0xFF || head[1] == 0xDA {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([head[2], head[3]]));
        let body = jpeg.get(at + 4..at + 2 + length)?;
        if head[1] == 0xE1 {
            if let Some(tiff) = body.strip_prefix(b"Exif\0\0") {
                return tags(tiff);
            }
        }
        at += 2 + length;
    }
}

fn tags(tiff: &[u8]) -> Option<Exif> {
    let little = tiff.starts_with(b"II");
    let u16_at = |i: usize| -> Option<u16> {
        let b = tiff.get(i..i.checked_add(2)?)?.try_into().ok()?;
        Some(if little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
    };
    let u32_at = |i: usize| -> Option<usize> {
        let b = tiff.get(i..i.checked_add(4)?)?.try_into().ok()?;
        Some(if little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) } as usize)
    };
    // Offset of the 12-byte entry with this tag in the directory at `ifd`.
    let entry = |ifd: usize, tag: u16| {
        (0..usize::from(u16_at(ifd)?)).map(|i| ifd + 2 + i * 12).find(|&e| u16_at(e) == Some(tag))
    };
    let text = |e: usize| {
        let start = u32_at(e + 8)?;
        let bytes = tiff.get(start..start.checked_add(19)?)?;
        Some(String::from_utf8_lossy(bytes).into_owned())
    };
    let main = u32_at(4)?;
    let orientation = entry(main, 0x0112).and_then(|e| u16_at(e + 8)).unwrap_or(1);
    let taken = entry(main, 0x8769)
        .and_then(|e| entry(u32_at(e + 8)?, 0x9003))
        .or_else(|| entry(main, 0x0132))
        .and_then(text);
    Some(Exif { orientation, taken })
}
