use omaview_core::*;
use std::fs;
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("omaview-test-{}-{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn make_png(path: &PathBuf, w: u32, h: u32, rgb: [u8; 3]) {
    let img = image::RgbImage::from_pixel(w, h, image::Rgb(rgb));
    img.save(path).unwrap();
}

#[test]
fn scan_and_sort() {
    let d = tmpdir("scan");
    make_png(&d.join("b.png"), 40, 30, [200, 0, 0]);
    make_png(&d.join("a.png"), 80, 60, [0, 200, 0]);
    fs::write(d.join("note.txt"), b"not an image").unwrap();
    fs::create_dir_all(d.join("sub")).unwrap();
    make_png(&d.join("sub/c.png"), 10, 10, [0, 0, 200]);

    let by_name = list_images(d.to_str().unwrap(), "name", false).unwrap();
    assert_eq!(by_name.len(), 2, "only top-level images");
    assert_eq!(by_name[0].name, "a.png");
    assert_eq!(by_name[0].width, Some(80));
    assert_eq!(by_name[0].height, Some(60));

    let by_size_desc = list_images(d.to_str().unwrap(), "size", true).unwrap();
    assert!(by_size_desc[0].size >= by_size_desc[1].size);

    let dirs = list_dirs(d.to_str().unwrap()).unwrap();
    assert_eq!(dirs.len(), 1);
    assert_eq!(dirs[0].name, "sub");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn thumbnail_cache_roundtrip() {
    let d = tmpdir("thumb");
    let p = d.join("big.png");
    make_png(&p, 640, 480, [30, 120, 200]);
    let url1 = thumbnail(p.to_str().unwrap(), 160).unwrap();
    assert!(url1.starts_with("data:image/jpeg;base64,"));
    // Second call hits the disk cache and returns the same bytes.
    let url2 = thumbnail(p.to_str().unwrap(), 160).unwrap();
    assert_eq!(url1, url2);
    let prev = preview(p.to_str().unwrap(), 800).unwrap();
    assert!(prev.starts_with("data:image/jpeg;base64,"));
    assert!(prev.len() > url1.len());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn file_ops() {
    let d = tmpdir("ops");
    let dest = tmpdir("ops-dest");
    let p = d.join("one.png");
    make_png(&p, 20, 20, [9, 9, 9]);

    let copied = copy_to(p.to_str().unwrap(), dest.to_str().unwrap()).unwrap();
    assert!(PathBuf::from(&copied).exists());
    // Copying again must not overwrite: it gets a " (2)" name.
    let copied2 = copy_to(p.to_str().unwrap(), dest.to_str().unwrap()).unwrap();
    assert_ne!(copied, copied2);

    let renamed = rename(&copied, "renamed.png").unwrap();
    assert!(renamed.ends_with("renamed.png"));
    assert!(rename(&renamed, "one (2).png").is_err(), "no overwrite");

    let made = mkdir(d.to_str().unwrap(), "newfolder").unwrap();
    assert!(PathBuf::from(made).is_dir());

    let moved = move_to(&renamed, d.to_str().unwrap()).unwrap();
    assert!(PathBuf::from(&moved).exists());
    assert!(!PathBuf::from(&renamed).exists());
    let _ = fs::remove_dir_all(&d);
    let _ = fs::remove_dir_all(&dest);
}

#[test]
fn rotate_save_copy() {
    let d = tmpdir("rot");
    let p = d.join("wide.png");
    make_png(&p, 100, 50, [255, 128, 0]);
    let out = rotate_save(p.to_str().unwrap(), 90).unwrap();
    assert!(out.contains("_rotated"));
    let (w, h) = image::image_dimensions(&out).unwrap();
    assert_eq!((w, h), (50, 100));
    assert!(rotate_save(p.to_str().unwrap(), 45).is_err());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn exif_empty_for_png() {
    let d = tmpdir("exif");
    let p = d.join("plain.png");
    make_png(&p, 10, 10, [1, 2, 3]);
    let info = exif_info(p.to_str().unwrap());
    assert!(info.make.is_none() && info.datetime.is_none());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn batch_convert_resize_format_watermark_no_overwrite() {
    let d = tmpdir("conv");
    let out = tmpdir("conv-out");
    let p = d.join("photo.png");
    make_png(&p, 800, 600, [40, 90, 160]);
    let before = fs::read(&p).unwrap();

    let opts = ConvertOpts {
        max_dim: 200,
        format: "jpg".into(),
        quality: 85,
        watermark: "OMA 2026".into(),
    };
    let dest = convert_image(p.to_str().unwrap(), out.to_str().unwrap(), &opts).unwrap();
    assert!(dest.ends_with("photo.jpg"));
    let (w, h) = image::image_dimensions(&dest).unwrap();
    assert_eq!((w, h), (200, 150));
    // Original untouched.
    assert_eq!(fs::read(&p).unwrap(), before);

    // Converting into the same folder/format never overwrites the original.
    let opts2 = ConvertOpts {
        max_dim: 0,
        format: String::new(),
        quality: 90,
        watermark: String::new(),
    };
    let dest2 = convert_image(p.to_str().unwrap(), d.to_str().unwrap(), &opts2).unwrap();
    assert_ne!(dest2, p.to_str().unwrap());
    assert_eq!(fs::read(&p).unwrap(), before);

    // WebP output works too.
    let opts3 = ConvertOpts {
        max_dim: 100,
        format: "webp".into(),
        quality: 80,
        watermark: String::new(),
    };
    let dest3 = convert_image(p.to_str().unwrap(), out.to_str().unwrap(), &opts3).unwrap();
    assert!(dest3.ends_with("photo.webp"));
    assert!(PathBuf::from(&dest3).exists());
    let _ = fs::remove_dir_all(&d);
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn parse_mounts_keeps_real_drives_only() {
    let text = "\
/dev/sda2 / ext4 rw,relatime 0 0
proc /proc proc rw 0 0
tmpfs /run/user/1000 tmpfs rw 0 0
/dev/sdb1 /mnt/data ext4 rw 0 0
/dev/sdc1 /media/bufflo/My\\040Disk vfat rw 0 0
/dev/sdb1 /mnt/data ext4 rw 0 0
/dev/loop0 /snap/core squashfs ro 0 0
192.168.0.10:/share /mnt/nas nfs4 rw 0 0
";
    let d = parse_mounts(text);
    let paths: Vec<&str> = d.iter().map(|x| x.path.as_str()).collect();
    assert_eq!(
        paths,
        vec!["/", "/media/bufflo/My Disk", "/mnt/data", "/mnt/nas"]
    );
    assert_eq!(d[0].name, "Root (/)");
    assert_eq!(d[1].name, "My Disk");
    // Live detection always offers root and home.
    let live = drives();
    assert!(live.iter().any(|x| x.path == "/"));
    assert!(live.iter().any(|x| x.kind == "home"));
}

#[test]
fn scan_search_and_cancel() {
    use std::sync::atomic::AtomicBool;
    let d = tmpdir("v2scan");
    fs::create_dir_all(d.join("sub/deep")).unwrap();
    make_png(&d.join("cat.png"), 30, 20, [200, 10, 10]);
    make_png(&d.join("sub/cat2.png"), 30, 20, [10, 200, 10]);
    make_png(&d.join("sub/deep/dog.png"), 60, 40, [10, 10, 200]);
    fs::write(d.join("sub/note.txt"), b"x").unwrap();

    let cancel = AtomicBool::new(false);
    let stats = scan_folder(d.to_str().unwrap(), &cancel, &mut |_, _, _| {}).unwrap();
    assert_eq!(stats.images, 3);
    assert_eq!(stats.folders, 3);
    assert!(stats.bytes > 0);
    assert_eq!(stats.by_ext.len(), 1);
    assert_eq!(stats.by_ext[0].ext, "png");
    assert_eq!(stats.by_ext[0].count, 3);
    assert!(!stats.cancelled);

    // Name search, recursive.
    let opts = SearchOpts {
        query: "CAT".into(),
        recursive: true,
        ..Default::default()
    };
    let r = search_images(d.to_str().unwrap(), &opts, &cancel, &mut |_, _, _| {}).unwrap();
    assert_eq!(r.items.len(), 2);
    assert_eq!(r.scanned_images, 3);

    // Format + size conditions exclude everything here.
    let opts = SearchOpts {
        ext: "jpg".into(),
        min_size: 1_000_000,
        recursive: true,
        ..Default::default()
    };
    let r = search_images(d.to_str().unwrap(), &opts, &cancel, &mut |_, _, _| {}).unwrap();
    assert!(r.items.is_empty());

    // Non-recursive search only sees the top folder.
    let opts = SearchOpts {
        query: "cat".into(),
        recursive: false,
        ..Default::default()
    };
    let r = search_images(d.to_str().unwrap(), &opts, &cancel, &mut |_, _, _| {}).unwrap();
    assert_eq!(r.items.len(), 1);

    // Date condition in the future excludes all.
    let opts = SearchOpts {
        from_mtime: 4_102_444_800, // 2100-01-01
        recursive: true,
        ..Default::default()
    };
    let r = search_images(d.to_str().unwrap(), &opts, &cancel, &mut |_, _, _| {}).unwrap();
    assert!(r.items.is_empty());

    // Cancelled before start: nothing scanned, flagged cancelled.
    let cancelled = AtomicBool::new(true);
    let stats = scan_folder(d.to_str().unwrap(), &cancelled, &mut |_, _, _| {}).unwrap();
    assert!(stats.cancelled);
    assert_eq!(stats.images, 0);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn cache_stats_limit_clear_prewarm() {
    use std::sync::atomic::AtomicBool;
    let d = tmpdir("v2cache");
    let cache = tmpdir("v2cache-dir");
    std::env::set_var("OMAVIEW_CACHE_DIR", &cache);
    make_png(&d.join("one.png"), 120, 90, [90, 90, 200]);
    make_png(&d.join("two.png"), 120, 90, [200, 90, 90]);

    let cancel = AtomicBool::new(false);
    let (done, failed, cancelled) =
        prewarm_cache(d.to_str().unwrap(), 160, &cancel, &mut |_, _, _| {}).unwrap();
    assert_eq!((done, failed, cancelled), (2, 0, false));

    let st = cache_stats();
    assert_eq!(st.files, 2);
    assert!(st.bytes > 0);
    assert!(st.dir.contains("thumbs"));

    let st = set_cache_limit(500).unwrap();
    assert_eq!(st.limit, 500);
    assert_eq!(cache_limit(), 500);
    // Below the floor clamps to 100.
    assert_eq!(set_cache_limit(10).unwrap().limit, 100);

    let removed = clear_cache().unwrap();
    assert_eq!(removed, 2);
    assert_eq!(cache_stats().files, 0);
    std::env::remove_var("OMAVIEW_CACHE_DIR");
    let _ = fs::remove_dir_all(&d);
    let _ = fs::remove_dir_all(&cache);
}

#[test]
fn list_dirs_hidden_toggle_and_root() {
    let d = tmpdir("hidden");
    fs::create_dir_all(d.join("visible")).unwrap();
    fs::create_dir_all(d.join(".hidden")).unwrap();
    fs::create_dir_all(d.join("visible/.inner")).unwrap();

    // Default: hidden folders are not listed (tree root is "/", not home,
    // so the frontend lists "/" and expands down from there).
    let plain = list_dirs(d.to_str().unwrap()).unwrap();
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].name, "visible");
    assert!(!plain[0].has_children, "only hidden child counts as none");

    let shown = list_dirs_opts(d.to_str().unwrap(), true).unwrap();
    let names: Vec<&str> = shown.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, vec![".hidden", "visible"]);
    assert!(shown[1].has_children);

    // Root listing works and is not limited to the home folder.
    let root = list_dirs("/").unwrap();
    assert!(!root.is_empty());
    assert!(root.iter().all(|x| x.path.starts_with('/')));
    assert!(root.iter().all(|x| !x.name.starts_with('.')));
    let _ = fs::remove_dir_all(&d);
}
