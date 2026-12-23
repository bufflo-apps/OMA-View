# OMA-View

Fast image viewer for Linux (OneMoreApp). ACDSee-style layout:
folder tree + thumbnail grid + preview, single-image view with filmstrip,
print layout sheet, and batch convert.

Version: omaview-v5 · v0.5.0

## Features

- Browse: favorites (Home stays here), folder tree rooted at `/`
  (every drive reachable; clicking a drive expands the tree to it),
  hidden-folder toggle, up-to-parent button, thumbnail grid (size slider, sort by
  name/date/size, multi-select with Ctrl/Shift), preview with size,
  dimensions and basic JPEG EXIF (camera, taken time, ISO, f-number,
  exposure, focal length).
- View: double-click for a large view, filmstrip below, prev/next,
  zoom (wheel/buttons), fit / 100%, pan, rotate, save rotated copy,
  slideshow (3 s).
- Print: full page / contact sheet 4·9·12·20, paper A4/A3/Letter/Legal,
  portrait/landscape, copies, crop-to-fill, then the system print dialog.
- Batch convert: selected photos — resize (longest side), format
  jpg/png/webp, JPEG quality, watermark text (ASCII), save folder.
  Originals are never overwritten.
- File ops: copy to / move to / trash / rename / new folder, each with a
  progress popup (progress / done / failed).
- Thumbnails load only for visible cells (max 6 at a time) with a bounded
  disk cache in `~/.cache/omaview/thumbs`, so big folders stay light.
- Drives: real mounts from /proc/mounts plus Home, /mnt and /media
  (external disks) in the left sidebar; type a path in the top bar and
  press Go / Enter to jump anywhere.
- Fullscreen: viewer button or F11, Esc exits; slideshow starts fullscreen.
- Scan: count images/bytes/per-format under the current folder including
  sub-folders, with progress popup and cancel.
- Search: file name, format, date range and size range, sub-folders
  included, results in the grid, progress popup and cancel.
- Cache: thumbnail cache file count/size, clear, file-count limit setting,
  and pre-build thumbnails for the current folder.
- 10 themes, English default / Korean in Settings (saved).

## Build

```bash
./build-appimage.sh --install-deps --install
```

Or run from source:

```bash
cargo tauri dev        # needs tauri-cli v2 and GTK/WebKit dev packages
cargo test -p omaview-core --manifest-path crates/omaview-core/Cargo.toml
```

## 한국어

리눅스용 빠른 이미지뷰어입니다. 왼쪽 드라이브·폴더 트리 + 썸네일 격자 +
미리보기, 한 장 크게 보기와 필름스트립, 전체화면, 인쇄 레이아웃, 이미지
일괄 변환(크기 줄이기·형식 바꾸기·워터마크, 원본 덮어쓰기 없음), 하위
폴더 포함 스캔·검색, 썸네일 캐시 관리를 지원합니다.
빌드는 `./build-appimage.sh --install-deps --install` 입니다.

## v4 (2026-12-23) — progress / status

- Common progress/status card: existing job popups (copy/move/trash/rename/batch convert/print/scan/search/cache) now use the shared pastel-caramel card with current item, real count + % (indeterminate when total is unknown), done auto-close and failed-stays-until-closed; folder list loading also shows start/done/failed.
- Bottom of the window shows `omaview-v5 · v0.5.0`.
