use omaview_core as core;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

// One long job at a time (scan / search / prewarm): progress is polled by
// the frontend, cancel flips the flag the core walk checks.
static JOB_CANCEL: AtomicBool = AtomicBool::new(false);
static JOB_DONE: AtomicU64 = AtomicU64::new(0);
static JOB_TOTAL: AtomicU64 = AtomicU64::new(0);
static JOB_CURRENT: Mutex<String> = Mutex::new(String::new());

fn job_begin() {
    JOB_CANCEL.store(false, Ordering::Relaxed);
    JOB_DONE.store(0, Ordering::Relaxed);
    JOB_TOTAL.store(0, Ordering::Relaxed);
    if let Ok(mut c) = JOB_CURRENT.lock() {
        c.clear();
    }
}
fn job_progress(done: u64, total: u64, path: &std::path::Path) {
    JOB_DONE.store(done, Ordering::Relaxed);
    JOB_TOTAL.store(total, Ordering::Relaxed);
    if let Ok(mut c) = JOB_CURRENT.lock() {
        *c = path.to_string_lossy().into_owned();
    }
}

#[derive(Serialize)]
struct JobStatus {
    done: u64,
    total: u64,
    current: String,
    cancelled: bool,
}

#[tauri::command]
fn job_status() -> JobStatus {
    JobStatus {
        done: JOB_DONE.load(Ordering::Relaxed),
        total: JOB_TOTAL.load(Ordering::Relaxed),
        current: JOB_CURRENT.lock().map(|c| c.clone()).unwrap_or_default(),
        cancelled: JOB_CANCEL.load(Ordering::Relaxed),
    }
}
#[tauri::command]
fn cancel_job() {
    JOB_CANCEL.store(true, Ordering::Relaxed);
}
#[tauri::command]
fn drives() -> Vec<core::Drive> {
    core::drives()
}
#[tauri::command]
async fn scan_folder(dir: String) -> Result<core::ScanStats, String> {
    job_begin();
    tauri::async_runtime::spawn_blocking(move || {
        core::scan_folder(&dir, &JOB_CANCEL, &mut |folders, images, p| {
            job_progress(images, 0, p);
            let _ = folders;
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
#[derive(serde::Deserialize)]
struct SearchArgs {
    query: String,
    ext: String,
    min_size: u64,
    max_size: u64,
    from_mtime: i64,
    to_mtime: i64,
    recursive: bool,
}
#[tauri::command]
async fn search_images(dir: String, opts: SearchArgs) -> Result<core::SearchResult, String> {
    job_begin();
    tauri::async_runtime::spawn_blocking(move || {
        let o = core::SearchOpts {
            query: opts.query,
            ext: opts.ext,
            min_size: opts.min_size,
            max_size: opts.max_size,
            from_mtime: opts.from_mtime,
            to_mtime: opts.to_mtime,
            recursive: opts.recursive,
            limit: 0,
        };
        core::search_images(&dir, &o, &JOB_CANCEL, &mut |_f, scanned, p| {
            job_progress(scanned, 0, p);
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn cache_stats() -> core::CacheStats {
    core::cache_stats()
}
#[tauri::command]
fn clear_cache() -> Result<u64, String> {
    core::clear_cache()
}
#[tauri::command]
fn set_cache_limit(limit: usize) -> Result<core::CacheStats, String> {
    core::set_cache_limit(limit)
}
#[derive(Serialize)]
struct PrewarmResult {
    done: u64,
    failed: u64,
    cancelled: bool,
}
#[tauri::command]
async fn prewarm_cache(dir: String, size: u32) -> Result<PrewarmResult, String> {
    job_begin();
    tauri::async_runtime::spawn_blocking(move || {
        core::prewarm_cache(&dir, size, &JOB_CANCEL, &mut |done, total, p| {
            job_progress(done, total, p);
        })
        .map(|(done, failed, cancelled)| PrewarmResult {
            done,
            failed,
            cancelled,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn places() -> Vec<core::Place> {
    core::places()
}
#[tauri::command]
fn home() -> String {
    core::home_dir().to_string_lossy().into_owned()
}
#[tauri::command]
async fn list_dirs(dir: String, show_hidden: Option<bool>) -> Result<Vec<core::DirEntry>, String> {
    let show_hidden = show_hidden.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || core::list_dirs_opts(&dir, show_hidden))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn list_images(
    dir: String,
    sort: String,
    desc: bool,
) -> Result<Vec<core::ImageEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || core::list_images(&dir, &sort, desc))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn thumbnail(path: String, size: u32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || core::thumbnail(&path, size))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn preview(path: String, max: u32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || core::preview(&path, max))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn exif_info(path: String) -> core::ExifInfo {
    tauri::async_runtime::spawn_blocking(move || core::exif_info(&path))
        .await
        .unwrap_or_default()
}
#[tauri::command]
fn copy_to(src: String, dest_dir: String) -> Result<String, String> {
    core::copy_to(&src, &dest_dir)
}
#[tauri::command]
fn move_to(src: String, dest_dir: String) -> Result<String, String> {
    core::move_to(&src, &dest_dir)
}
#[tauri::command]
fn trash(path: String) -> Result<String, String> {
    core::trash(&path)
}
#[tauri::command]
fn rename(path: String, new_name: String) -> Result<String, String> {
    core::rename(&path, &new_name)
}
#[tauri::command]
fn mkdir(parent: String, name: String) -> Result<String, String> {
    core::mkdir(&parent, &name)
}
#[tauri::command]
async fn rotate_save(path: String, degrees: i32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || core::rotate_save(&path, degrees))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn convert_image(
    src: String,
    dest_dir: String,
    opts: core::ConvertOpts,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || core::convert_image(&src, &dest_dir, &opts))
        .await
        .map_err(|e| e.to_string())?
}
/// Own process RSS in MB (Linux /proc), for the version-corner display.
#[tauri::command]
fn memory_usage() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
        })
        .map(|kb| kb / 1024)
        .unwrap_or(0)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            places,
            home,
            list_dirs,
            list_images,
            thumbnail,
            preview,
            exif_info,
            copy_to,
            move_to,
            trash,
            rename,
            mkdir,
            rotate_save,
            convert_image,
            memory_usage,
            drives,
            scan_folder,
            search_images,
            cache_stats,
            clear_cache,
            set_cache_limit,
            prewarm_cache,
            job_status,
            cancel_job
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-View");
}
