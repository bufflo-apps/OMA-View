//! OMA-View core: image folder scan, thumbnail disk cache (bounded),
//! basic JPEG EXIF, and file operations (copy/move/trash/rename/mkdir).
use base64::Engine;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub type R<T> = Result<T, String>;
fn err<T>(m: impl Into<String>) -> R<T> {
    Err(m.into())
}

pub const IMAGE_EXTS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "avif", "heic", "heif",
];

pub fn is_image(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn expand_home(s: &str) -> PathBuf {
    if let Some(rest) = s.strip_prefix("~/") {
        home_dir().join(rest)
    } else if s == "~" {
        home_dir()
    } else {
        PathBuf::from(s)
    }
}

fn mtime_secs(p: &Path) -> i64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Serialize, Clone, Debug)]
pub struct ImageEntry {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub mtime: i64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub ext: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub has_children: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Place {
    pub name: String,
    pub path: String,
}

/// Standard picture places that exist on this machine.
pub fn places() -> Vec<Place> {
    let home = home_dir();
    let cand = [
        ("Pictures", home.join("Pictures")),
        ("사진", home.join("사진")),
        ("Desktop", home.join("Desktop")),
        ("바탕화면", home.join("바탕화면")),
        ("Downloads", home.join("Downloads")),
        ("다운로드", home.join("다운로드")),
        ("Home", home.clone()),
    ];
    let mut out: Vec<Place> = Vec::new();
    for (name, p) in cand {
        if p.is_dir() && !out.iter().any(|x: &Place| x.path == p.to_string_lossy()) {
            out.push(Place {
                name: name.into(),
                path: p.to_string_lossy().into_owned(),
            });
        }
    }
    out
}

/// Immediate sub-directories of `dir` (for the folder tree), name-sorted.
/// Hidden folders (name starts with '.') are skipped unless `show_hidden`.
pub fn list_dirs(dir: &str) -> R<Vec<DirEntry>> {
    list_dirs_opts(dir, false)
}

pub fn list_dirs_opts(dir: &str, show_hidden: bool) -> R<Vec<DirEntry>> {
    let d = expand_home(dir);
    let mut out = Vec::new();
    for e in fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
        if !show_hidden && e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            let has_children = fs::read_dir(&p)
                .map(|mut it| {
                    it.any(|c| {
                        c.map(|c| {
                            c.path().is_dir()
                                && (show_hidden
                                    || !c.file_name().to_string_lossy().starts_with('.'))
                        })
                        .unwrap_or(false)
                    })
                })
                .unwrap_or(false);
            out.push(DirEntry {
                name: e.file_name().to_string_lossy().into_owned(),
                path: p.to_string_lossy().into_owned(),
                has_children,
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

/// Image dimensions from the header only (no full decode).
pub fn image_dims(p: &Path) -> (Option<u32>, Option<u32>) {
    match image::image_dimensions(p) {
        Ok((w, h)) => (Some(w), Some(h)),
        Err(_) => (None, None),
    }
}

/// Scan one folder (non-recursive) for images and sort them.
/// sort: "name" | "date" | "size", ascending unless `desc`.
pub fn list_images(dir: &str, sort: &str, desc: bool) -> R<Vec<ImageEntry>> {
    let d = expand_home(dir);
    if !d.is_dir() {
        return err(format!("not a folder: {}", d.display()));
    }
    let mut out = Vec::new();
    for e in fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        if p.is_file() && is_image(&p) {
            let meta = match e.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let (width, height) = image_dims(&p);
            out.push(ImageEntry {
                name: e.file_name().to_string_lossy().into_owned(),
                path: p.to_string_lossy().into_owned(),
                size: meta.len(),
                mtime: mtime_secs(&p),
                width,
                height,
                ext: p
                    .extension()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase(),
            });
        }
    }
    sort_images(&mut out, sort, desc);
    Ok(out)
}

pub fn sort_images(v: &mut [ImageEntry], sort: &str, desc: bool) {
    match sort {
        "date" => v.sort_by(|a, b| a.mtime.cmp(&b.mtime).then(a.name.cmp(&b.name))),
        "size" => v.sort_by(|a, b| a.size.cmp(&b.size).then(a.name.cmp(&b.name))),
        _ => v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
    }
    if desc {
        v.reverse();
    }
}

// ---------- thumbnails: bounded disk cache ----------

const THUMB_CACHE_MAX_FILES: usize = 4000;

fn thumb_cache_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("OMAVIEW_CACHE_DIR") {
        return PathBuf::from(d).join("thumbs");
    }
    home_dir().join(".cache/omaview/thumbs")
}

fn thumb_cache_path(path: &Path, size: u32) -> PathBuf {
    let meta = fs::metadata(path).ok();
    let key = format!(
        "{}|{}|{}|{}",
        path.display(),
        meta.as_ref().map(|m| m.len()).unwrap_or(0),
        mtime_secs(path),
        size
    );
    let mut h: u64 = 0xcbf29ce484222325;
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    thumb_cache_dir().join(format!("{h:016x}.jpg"))
}

fn prune_thumb_cache() {
    let dir = thumb_cache_dir();
    let mut files: Vec<(PathBuf, i64)> = match fs::read_dir(&dir) {
        Ok(rd) => rd
            .flatten()
            .map(|e| (e.path(), mtime_secs(&e.path())))
            .collect(),
        Err(_) => return,
    };
    let limit = cache_limit();
    if files.len() <= limit {
        return;
    }
    files.sort_by_key(|f| f.1);
    for (p, _) in files.iter().take(files.len() - limit) {
        let _ = fs::remove_file(p);
    }
}

fn data_url_jpeg(img: &image::DynamicImage) -> R<String> {
    let mut buf = std::io::Cursor::new(Vec::new());
    img.to_rgb8()
        .write_to(&mut buf, image::ImageFormat::Jpeg)
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
    ))
}

/// Thumbnail data URL, disk-cached by path+size+mtime.
/// The frontend only asks for visible cells, so big folders stay light.
pub fn thumbnail(path: &str, size: u32) -> R<String> {
    let size = size.clamp(48, 512);
    let p = expand_home(path);
    let cache = thumb_cache_path(&p, size);
    if let Ok(data) = fs::read(&cache) {
        return Ok(format!(
            "data:image/jpeg;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(data)
        ));
    }
    let img = image::open(&p).map_err(|e| e.to_string())?;
    let thumb = img.thumbnail(size, size);
    let mut buf = std::io::Cursor::new(Vec::new());
    thumb
        .to_rgb8()
        .write_to(&mut buf, image::ImageFormat::Jpeg)
        .map_err(|e| e.to_string())?;
    let bytes = buf.into_inner();
    if let Some(parent) = cache.parent() {
        let _ = fs::create_dir_all(parent);
    }
    // Write via temp + rename so a killed app never leaves a broken thumb.
    let tmp = cache.with_extension("tmp");
    if fs::write(&tmp, &bytes).is_ok() {
        let _ = fs::rename(&tmp, &cache);
    }
    prune_thumb_cache();
    Ok(format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Larger preview for the single-image view / print layout.
pub fn preview(path: &str, max: u32) -> R<String> {
    let max = max.clamp(320, 2560);
    let p = expand_home(path);
    let img = image::open(&p).map_err(|e| e.to_string())?;
    data_url_jpeg(&img.thumbnail(max, max))
}

// ---------- basic JPEG EXIF ----------

#[derive(Serialize, Clone, Debug, Default)]
pub struct ExifInfo {
    pub make: Option<String>,
    pub model: Option<String>,
    pub datetime: Option<String>,
    pub iso: Option<String>,
    pub fnumber: Option<String>,
    pub exposure: Option<String>,
    pub focal: Option<String>,
}

fn exif_u16(d: &[u8], off: usize, le: bool) -> Option<u16> {
    let b = d.get(off..off + 2)?;
    Some(if le {
        u16::from_le_bytes([b[0], b[1]])
    } else {
        u16::from_be_bytes([b[0], b[1]])
    })
}
fn exif_u32(d: &[u8], off: usize, le: bool) -> Option<u32> {
    let b = d.get(off..off + 4)?;
    Some(if le {
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    } else {
        u32::from_be_bytes([b[0], b[1], b[2], b[3]])
    })
}

/// Read the handful of EXIF tags the info panel shows. JPEG only;
/// anything else returns an empty struct (not an error).
pub fn exif_info(path: &str) -> ExifInfo {
    let p = expand_home(path);
    let data = match fs::read(&p) {
        Ok(d) => d,
        Err(_) => return ExifInfo::default(),
    };
    parse_exif(&data).unwrap_or_default()
}

fn parse_exif(data: &[u8]) -> Option<ExifInfo> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    let tiff: &[u8] = loop {
        if i + 4 > data.len() || data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        if len < 2 || i + 2 + len > data.len() {
            return None;
        }
        let seg = &data[i + 4..i + 2 + len];
        if marker == 0xE1 && seg.starts_with(b"Exif\0\0") {
            break &seg[6..];
        }
        if marker == 0xDA {
            return None;
        }
        i += 2 + len;
    };
    if tiff.len() < 8 {
        return None;
    }
    let le = &tiff[0..2] == b"II";
    if !le && &tiff[0..2] != b"MM" {
        return None;
    }
    let mut info = ExifInfo::default();
    let read_ifd = |off: usize, info: &mut ExifInfo| -> Option<usize> {
        let count = exif_u16(tiff, off, le)? as usize;
        let mut exif_ifd = None;
        for n in 0..count {
            let e = off + 2 + n * 12;
            let tag = exif_u16(tiff, e, le)?;
            let typ = exif_u16(tiff, e + 2, le)?;
            let cnt = exif_u32(tiff, e + 4, le)? as usize;
            let type_size = match typ {
                1 | 2 | 6 | 7 => 1,
                3 | 8 => 2,
                4 | 9 | 11 => 4,
                5 | 10 | 12 => 8,
                _ => 1,
            };
            let total = cnt.saturating_mul(type_size);
            let val_off = if total <= 4 {
                e + 8
            } else {
                exif_u32(tiff, e + 8, le)? as usize
            };
            let ascii = |tiff: &[u8]| -> Option<String> {
                let b = tiff.get(val_off..val_off + cnt)?;
                Some(
                    String::from_utf8_lossy(b)
                        .trim_end_matches('\0')
                        .trim()
                        .to_string(),
                )
                .filter(|s| !s.is_empty())
            };
            let rational = |tiff: &[u8]| -> Option<f64> {
                let num = exif_u32(tiff, val_off, le)? as f64;
                let den = exif_u32(tiff, val_off + 4, le)? as f64;
                if den == 0.0 {
                    None
                } else {
                    Some(num / den)
                }
            };
            match tag {
                0x010F => info.make = ascii(tiff),
                0x0110 => info.model = ascii(tiff),
                0x0132 | 0x9003 => {
                    if info.datetime.is_none() || tag == 0x9003 {
                        info.datetime = ascii(tiff);
                    }
                }
                0x8769 => exif_ifd = exif_u32(tiff, e + 8, le).map(|v| v as usize),
                0x8827 => {
                    info.iso = exif_u16(tiff, val_off, le).map(|v| v.to_string());
                }
                0x829D => {
                    info.fnumber = rational(tiff).map(|v| format!("f/{v:.1}"));
                }
                0x829A => {
                    info.exposure = rational(tiff).map(|v| {
                        if v >= 1.0 {
                            format!("{v:.1}s")
                        } else if v > 0.0 {
                            format!("1/{}s", (1.0 / v).round() as i64)
                        } else {
                            format!("{v}s")
                        }
                    });
                }
                0x920A => {
                    info.focal = rational(tiff).map(|v| format!("{v:.0}mm"));
                }
                _ => {}
            }
        }
        exif_ifd
    };
    let ifd0 = exif_u32(tiff, 4, le)? as usize;
    if let Some(sub) = read_ifd(ifd0, &mut info) {
        let _ = read_ifd(sub, &mut info);
    }
    Some(info)
}

// ---------- file operations ----------

fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let mut cand = dir.join(name);
    if !cand.exists() {
        return cand;
    }
    let stem = Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| name.into());
    let ext = Path::new(name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for n in 2..10000 {
        cand = dir.join(format!("{stem} ({n}){ext}"));
        if !cand.exists() {
            return cand;
        }
    }
    cand
}

/// Copy one file into a folder. Returns the new path.
pub fn copy_to(src: &str, dest_dir: &str) -> R<String> {
    let s = expand_home(src);
    let d = expand_home(dest_dir);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let name = s
        .file_name()
        .ok_or("bad path")?
        .to_string_lossy()
        .into_owned();
    let dest = unique_dest(&d, &name);
    fs::copy(&s, &dest).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().into_owned())
}

/// Move one file into a folder (rename, copy+delete across devices).
pub fn move_to(src: &str, dest_dir: &str) -> R<String> {
    let s = expand_home(src);
    let d = expand_home(dest_dir);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let name = s
        .file_name()
        .ok_or("bad path")?
        .to_string_lossy()
        .into_owned();
    let dest = unique_dest(&d, &name);
    if fs::rename(&s, &dest).is_err() {
        fs::copy(&s, &dest).map_err(|e| e.to_string())?;
        fs::remove_file(&s).map_err(|e| e.to_string())?;
    }
    Ok(dest.to_string_lossy().into_owned())
}

/// Send one file to the freedesktop trash.
pub fn trash(path: &str) -> R<String> {
    let p = expand_home(path);
    if !p.exists() {
        return err(format!("not found: {}", p.display()));
    }
    let trash_root = home_dir().join(".local/share/Trash");
    let files_dir = trash_root.join("files");
    let info_dir = trash_root.join("info");
    fs::create_dir_all(&files_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&info_dir).map_err(|e| e.to_string())?;
    let name = p
        .file_name()
        .ok_or("bad path")?
        .to_string_lossy()
        .into_owned();
    let dest = unique_dest(&files_dir, &name);
    let dest_name = dest.file_name().unwrap().to_string_lossy().into_owned();
    let abs = if p.is_absolute() {
        p.clone()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(&p)
    };
    let info = format!(
        "[Trash Info]\nPath={}\nDeletionDate={}\n",
        abs.to_string_lossy(),
        trash_date()
    );
    fs::write(info_dir.join(format!("{dest_name}.trashinfo")), info).map_err(|e| e.to_string())?;
    if fs::rename(&p, &dest).is_err() {
        fs::copy(&p, &dest).map_err(|e| e.to_string())?;
        fs::remove_file(&p).map_err(|e| e.to_string())?;
    }
    Ok(dest.to_string_lossy().into_owned())
}

fn trash_date() -> String {
    // Local time via `date` (no chrono dependency, same as other Bufflo apps).
    std::process::Command::new("date")
        .arg("+%Y-%m-%dT%H:%M:%S")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "1970-01-01T00:00:00".into())
}

/// Rename one file in place. Refuses to overwrite.
pub fn rename(path: &str, new_name: &str) -> R<String> {
    let p = expand_home(path);
    let clean = new_name.trim();
    if clean.is_empty() || clean.contains('/') || clean.contains('\\') {
        return err("bad name");
    }
    let parent = p.parent().ok_or("bad path")?;
    let dest = parent.join(clean);
    if dest.exists() {
        return err(format!("already exists: {clean}"));
    }
    fs::rename(&p, &dest).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().into_owned())
}

pub fn mkdir(parent: &str, name: &str) -> R<String> {
    let clean = name.trim();
    if clean.is_empty() || clean.contains('/') || clean.contains('\\') {
        return err("bad name");
    }
    let dest = expand_home(parent).join(clean);
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().into_owned())
}

/// Save a 90-degree-step rotated copy next to the original (`_rotated`).
/// degrees: 90 | 180 | 270 (clockwise).
pub fn rotate_save(path: &str, degrees: i32) -> R<String> {
    let p = expand_home(path);
    let img = image::open(&p).map_err(|e| e.to_string())?;
    let out = match ((degrees % 360) + 360) % 360 {
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        _ => return err("degrees must be 90, 180 or 270"),
    };
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "image".into());
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_else(|| "jpg".into());
    let parent = p.parent().ok_or("bad path")?;
    let dest = unique_dest(parent, &format!("{stem}_rotated.{ext}"));
    out.save(&dest).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().into_owned())
}

// ---------- batch convert: resize / format / watermark ----------

/// 5x7 bitmap glyphs for watermark text (ASCII letters/digits/punct).
fn glyph(c: char) -> Option<[u8; 7]> {
    // Each row is 5 bits, MSB = leftmost pixel.
    Some(match c.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x0A, 0x04, 0x04, 0x04, 0x0A, 0x11],
        'Y' => [0x11, 0x0A, 0x04, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x0E, 0x11, 0x01, 0x06, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        ' ' => [0, 0, 0, 0, 0, 0, 0],
        '-' => [0, 0, 0, 0x1F, 0, 0, 0],
        '_' => [0, 0, 0, 0, 0, 0, 0x1F],
        '.' => [0, 0, 0, 0, 0, 0x0C, 0x0C],
        '@' => [0x0E, 0x11, 0x17, 0x15, 0x17, 0x10, 0x0E],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        _ => return None,
    })
}

/// Draw watermark text bottom-right on a translucent dark plate.
fn draw_watermark(img: &mut image::RgbImage, text: &str) {
    let text: String = text
        .chars()
        .filter(|c| glyph(*c).is_some())
        .take(48)
        .collect();
    if text.trim().is_empty() {
        return;
    }
    let (w, h) = img.dimensions();
    let scale = ((w / 320).max(2)).min(8);
    let char_w = 6 * scale;
    let text_w = char_w * text.chars().count() as u32;
    let text_h = 7 * scale;
    let pad = 6 * scale / 2 + 4;
    let box_w = text_w + pad * 2;
    let box_h = text_h + pad * 2;
    if box_w + 8 >= w || box_h + 8 >= h {
        return;
    }
    let x0 = w - box_w - 12;
    let y0 = h - box_h - 12;
    for y in y0..y0 + box_h {
        for x in x0..x0 + box_w {
            let p = img.get_pixel_mut(x, y);
            p.0 = [
                (p.0[0] as u32 * 45 / 100) as u8,
                (p.0[1] as u32 * 45 / 100) as u8,
                (p.0[2] as u32 * 45 / 100) as u8,
            ];
        }
    }
    for (ci, c) in text.chars().enumerate() {
        let rows = glyph(c).unwrap();
        for (ry, row) in rows.iter().enumerate() {
            for rx in 0..5u32 {
                if row & (0x10 >> rx) == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = x0 + pad + ci as u32 * char_w + rx * scale + dx;
                        let y = y0 + pad + ry as u32 * scale + dy;
                        if x < w && y < h {
                            *img.get_pixel_mut(x, y) = image::Rgb([255, 255, 255]);
                        }
                    }
                }
            }
        }
    }
}

#[derive(serde::Deserialize, Clone, Debug)]
pub struct ConvertOpts {
    /// Longest side cap in px; 0 = keep original size.
    pub max_dim: u32,
    /// "jpg" | "png" | "webp" | "" (keep original format)
    pub format: String,
    /// JPEG quality 1-100.
    pub quality: u8,
    /// Watermark text; empty = none. ASCII letters/digits.
    pub watermark: String,
}

/// Convert one image into `dest_dir`. Never overwrites: the result gets a
/// unique name, and converting into the source folder is allowed because
/// the original file is never the destination.
pub fn convert_image(src: &str, dest_dir: &str, opts: &ConvertOpts) -> R<String> {
    let s = expand_home(src);
    let d = expand_home(dest_dir);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let mut img = image::open(&s).map_err(|e| e.to_string())?;
    if opts.max_dim > 0 && (img.width() > opts.max_dim || img.height() > opts.max_dim) {
        img = img.thumbnail(opts.max_dim, opts.max_dim);
    }
    let mut rgb = img.to_rgb8();
    if !opts.watermark.trim().is_empty() {
        draw_watermark(&mut rgb, opts.watermark.trim());
    }
    let stem = s
        .file_stem()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_else(|| "image".into());
    let fmt = if opts.format.is_empty() {
        s.extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_else(|| "jpg".into())
    } else {
        opts.format.to_ascii_lowercase()
    };
    let ext = match fmt.as_str() {
        "jpg" | "jpeg" => "jpg",
        "png" => "png",
        "webp" => "webp",
        other => return err(format!("unsupported format: {other}")),
    };
    // Same folder + same format would target the original name; unique_dest
    // turns that into "name (2).ext", so the original is never overwritten.
    let dest = unique_dest(&d, &format!("{stem}.{ext}"));
    match ext {
        "jpg" => {
            let file = fs::File::create(&dest).map_err(|e| e.to_string())?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                std::io::BufWriter::new(file),
                opts.quality.clamp(1, 100),
            );
            enc.encode_image(&rgb).map_err(|e| e.to_string())?;
        }
        _ => {
            rgb.save(&dest).map_err(|e| e.to_string())?;
        }
    }
    Ok(dest.to_string_lossy().into_owned())
}

// ---------- v2: drives, scan, search, cache management ----------
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Drive {
    pub name: String,
    pub path: String,
    pub kind: String,
}

fn unescape_mount(s: &str) -> String {
    s.replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

/// Parse /proc/mounts content into user-visible drives. Pure for tests.
pub fn parse_mounts(text: &str) -> Vec<Drive> {
    const SKIP_FS: &[&str] = &[
        "proc",
        "sysfs",
        "devtmpfs",
        "devpts",
        "tmpfs",
        "cgroup",
        "cgroup2",
        "pstore",
        "bpf",
        "tracefs",
        "debugfs",
        "securityfs",
        "mqueue",
        "hugetlbfs",
        "configfs",
        "fusectl",
        "ramfs",
        "autofs",
        "binfmt_misc",
        "efivarfs",
        "squashfs",
        "overlay",
    ];
    const SKIP_PREFIX: &[&str] = &["/proc", "/sys", "/dev", "/run", "/snap"];
    let mut out: Vec<Drive> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 3 {
            continue;
        }
        let mount = unescape_mount(f[1]);
        let fstype = f[2];
        if SKIP_FS.contains(&fstype) {
            continue;
        }
        if SKIP_PREFIX
            .iter()
            .any(|p| mount == *p || mount.starts_with(&format!("{p}/")))
        {
            continue;
        }
        if out.iter().any(|d: &Drive| d.path == mount) {
            continue;
        }
        let name = if mount == "/" {
            "Root (/)".to_string()
        } else {
            mount.rsplit('/').next().unwrap_or(&mount).to_string()
        };
        out.push(Drive {
            name,
            path: mount,
            kind: fstype.to_string(),
        });
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// Drives / mounts a user can jump to: real mounts from /proc/mounts plus
/// Home, /mnt and /media children (external disks) even if not in mounts.
pub fn drives() -> Vec<Drive> {
    let mut out = fs::read_to_string("/proc/mounts")
        .map(|t| parse_mounts(&t))
        .unwrap_or_default();
    let add = |name: String, path: PathBuf, kind: &str, out: &mut Vec<Drive>| {
        let p = path.to_string_lossy().into_owned();
        if path.is_dir() && !out.iter().any(|d| d.path == p) {
            out.push(Drive {
                name,
                path: p,
                kind: kind.into(),
            });
        }
    };
    // Home may already be a mount point; label it Home either way.
    let home_path = home_dir().to_string_lossy().into_owned();
    if let Some(d) = out.iter_mut().find(|d| d.path == home_path) {
        d.name = "Home".into();
        d.kind = "home".into();
    } else {
        add("Home".into(), home_dir(), "home", &mut out);
    }
    for base in ["/mnt", "/media"] {
        if let Ok(rd) = fs::read_dir(base) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    // /media/<user>/<disk> is one level deeper on Ubuntu.
                    let mut added = false;
                    if base == "/media" {
                        if let Ok(sub) = fs::read_dir(&p) {
                            for s in sub.flatten() {
                                if s.path().is_dir() {
                                    add(
                                        s.file_name().to_string_lossy().into_owned(),
                                        s.path(),
                                        "removable",
                                        &mut out,
                                    );
                                    added = true;
                                }
                            }
                        }
                    }
                    if !added {
                        add(
                            e.file_name().to_string_lossy().into_owned(),
                            p,
                            "mount",
                            &mut out,
                        );
                    }
                }
            }
        }
        add(base.into(), PathBuf::from(base), "mount", &mut out);
    }
    if !out.iter().any(|d| d.path == "/") {
        out.push(Drive {
            name: "Root (/)".into(),
            path: "/".into(),
            kind: "root".into(),
        });
    }
    out
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct ExtStat {
    pub ext: String,
    pub count: u64,
    pub bytes: u64,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct ScanStats {
    pub root: String,
    pub folders: u64,
    pub images: u64,
    pub bytes: u64,
    pub errors: u64,
    pub cancelled: bool,
    pub by_ext: Vec<ExtStat>,
}

/// Walk images under root (recursive or one level). Symlinked folders are
/// not followed, so symlink loops cannot hang the scan.
fn walk_images(
    root: &Path,
    recursive: bool,
    cancel: &AtomicBool,
    on_folder: &mut dyn FnMut(u64, &Path),
    on_image: &mut dyn FnMut(&Path, u64) -> bool, // return false to stop
) -> (u64, u64, bool) {
    // returns (folders visited, unreadable entries, cancelled)
    let mut folders = 0u64;
    let mut errors = 0u64;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return (folders, errors, true);
        }
        folders += 1;
        on_folder(folders, &dir);
        let rd = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        for e in rd {
            if cancel.load(Ordering::Relaxed) {
                return (folders, errors, true);
            }
            let e = match e {
                Ok(e) => e,
                Err(_) => {
                    errors += 1;
                    continue;
                }
            };
            let p = e.path();
            let ft = match e.file_type() {
                Ok(f) => f,
                Err(_) => continue,
            };
            if ft.is_dir() {
                if recursive {
                    stack.push(p);
                }
            } else if ft.is_file() && is_image(&p) {
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                if !on_image(&p, size) {
                    return (folders, errors, cancel.load(Ordering::Relaxed));
                }
            }
        }
    }
    (folders, errors, false)
}

/// Scan a folder and all sub-folders: image count / bytes / per-format.
pub fn scan_folder(
    dir: &str,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &Path),
) -> R<ScanStats> {
    let root = expand_home(dir);
    if !root.is_dir() {
        return err(format!("not a folder: {}", root.display()));
    }
    let mut stats = ScanStats {
        root: root.to_string_lossy().into_owned(),
        ..Default::default()
    };
    let mut by_ext: BTreeMap<String, ExtStat> = BTreeMap::new();
    let (folders, errors, cancelled) = {
        let images = std::cell::Cell::new(0u64);
        let mut bytes = 0u64;
        let r = walk_images(
            &root,
            true,
            cancel,
            &mut |f, p| progress(f, images.get(), p),
            &mut |p, size| {
                images.set(images.get() + 1);
                bytes += size;
                let ext = p
                    .extension()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let e = by_ext.entry(ext.clone()).or_insert(ExtStat {
                    ext,
                    count: 0,
                    bytes: 0,
                });
                e.count += 1;
                e.bytes += size;
                true
            },
        );
        stats.images = images.get();
        stats.bytes = bytes;
        r
    };
    stats.folders = folders;
    stats.errors = errors;
    stats.cancelled = cancelled;
    let mut v: Vec<ExtStat> = by_ext.into_values().collect();
    v.sort_by(|a, b| b.count.cmp(&a.count).then(a.ext.cmp(&b.ext)));
    stats.by_ext = v;
    Ok(stats)
}

#[derive(Clone, Debug, Default)]
pub struct SearchOpts {
    pub query: String,
    pub ext: String,     // "" = any
    pub min_size: u64,   // bytes, 0 = no limit
    pub max_size: u64,   // bytes, 0 = no limit
    pub from_mtime: i64, // epoch secs, 0 = no limit
    pub to_mtime: i64,   // epoch secs, 0 = no limit
    pub recursive: bool,
    pub limit: usize, // 0 = default cap
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct SearchResult {
    pub items: Vec<ImageEntry>,
    pub scanned_folders: u64,
    pub scanned_images: u64,
    pub cancelled: bool,
    pub truncated: bool,
}

/// Search image file names under root with format/date/size conditions.
pub fn search_images(
    dir: &str,
    opts: &SearchOpts,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &Path),
) -> R<SearchResult> {
    let root = expand_home(dir);
    if !root.is_dir() {
        return err(format!("not a folder: {}", root.display()));
    }
    let limit = if opts.limit == 0 { 5000 } else { opts.limit };
    let q = opts.query.trim().to_lowercase();
    let want_ext = opts.ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let mut result = SearchResult::default();
    let scanned = std::cell::Cell::new(0u64);
    let (folders, _errors, cancelled) = walk_images(
        &root,
        opts.recursive,
        cancel,
        &mut |f, p| progress(f, scanned.get(), p),
        &mut |p, size| {
            scanned.set(scanned.get() + 1);
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                return true;
            }
            let ext = p
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !want_ext.is_empty() && ext != want_ext {
                return true;
            }
            if opts.min_size > 0 && size < opts.min_size {
                return true;
            }
            if opts.max_size > 0 && size > opts.max_size {
                return true;
            }
            let mtime = mtime_secs(p);
            if opts.from_mtime > 0 && mtime < opts.from_mtime {
                return true;
            }
            if opts.to_mtime > 0 && mtime > opts.to_mtime {
                return true;
            }
            if result.items.len() >= limit {
                result.truncated = true;
                return false;
            }
            let (width, height) = image_dims(p);
            result.items.push(ImageEntry {
                name,
                path: p.to_string_lossy().into_owned(),
                size,
                mtime,
                width,
                height,
                ext,
            });
            true
        },
    );
    result.scanned_folders = folders;
    result.scanned_images = scanned.get();
    result.cancelled = cancelled;
    sort_images(&mut result.items, "name", false);
    Ok(result)
}

// ---------- cache management ----------

#[derive(Serialize, Clone, Debug)]
pub struct CacheStats {
    pub dir: String,
    pub files: u64,
    pub bytes: u64,
    pub limit: usize,
}

fn cache_limit_file() -> PathBuf {
    thumb_cache_dir()
        .parent()
        .map(|p| p.join("cache-limit.txt"))
        .unwrap_or_else(|| PathBuf::from("cache-limit.txt"))
}

/// Configured thumbnail cache file cap (persisted next to the cache).
pub fn cache_limit() -> usize {
    fs::read_to_string(cache_limit_file())
        .ok()
        .and_then(|t| t.trim().parse::<usize>().ok())
        .filter(|n| *n >= 100)
        .unwrap_or(THUMB_CACHE_MAX_FILES)
}

pub fn set_cache_limit(n: usize) -> R<CacheStats> {
    let n = n.clamp(100, 100_000);
    let f = cache_limit_file();
    if let Some(parent) = f.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&f, n.to_string()).map_err(|e| e.to_string())?;
    prune_thumb_cache();
    Ok(cache_stats())
}

pub fn cache_stats() -> CacheStats {
    let dir = thumb_cache_dir();
    let (mut files, mut bytes) = (0u64, 0u64);
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            if e.path().is_file() {
                files += 1;
                bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    CacheStats {
        dir: dir.to_string_lossy().into_owned(),
        files,
        bytes,
        limit: cache_limit(),
    }
}

/// Delete every cached thumbnail. Returns how many files were removed.
pub fn clear_cache() -> R<u64> {
    let dir = thumb_cache_dir();
    let mut removed = 0u64;
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            if e.path().is_file() && fs::remove_file(e.path()).is_ok() {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

/// Pre-build thumbnails for every image in a folder (one level), so the
/// grid opens instantly later. Returns (done, failed, cancelled).
pub fn prewarm_cache(
    dir: &str,
    size: u32,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64, &Path),
) -> R<(u64, u64, bool)> {
    let root = expand_home(dir);
    if !root.is_dir() {
        return err(format!("not a folder: {}", root.display()));
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    let _ = walk_images(&root, false, cancel, &mut |_, _| {}, &mut |p, _| {
        paths.push(p.to_path_buf());
        true
    });
    let total = paths.len() as u64;
    let (mut done, mut failed) = (0u64, 0u64);
    for p in &paths {
        if cancel.load(Ordering::Relaxed) {
            return Ok((done, failed, true));
        }
        progress(done + failed, total, p);
        match thumbnail(&p.to_string_lossy(), size) {
            Ok(_) => done += 1,
            Err(_) => failed += 1,
        }
    }
    progress(total, total, &root);
    Ok((done, failed, false))
}
