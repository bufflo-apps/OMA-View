"use strict";
/* OMA-View v4 — image viewer (OneMoreApp).
   Browse: folder tree + thumbnail grid + preview (ACDSee-style layout).
   View: single image + filmstrip. Print: layout sheet + system print.
   Thumbnails load only for visible cells (IntersectionObserver, max 6
   concurrent, in-memory cache capped) so big folders stay light. */

const TAURI = window.__TAURI__ && window.__TAURI__.core;
const invoke = TAURI ? (c, a) => TAURI.invoke(c, a || {}) : null;
const DEMO = !invoke;

const THEMES = [
  ["dark-gray", "Dark Gray"], ["black", "Black"], ["dark-green", "Dark Green"],
  ["navy", "Navy"], ["caramel", "Cafe Caramel"], ["light-gray", "Light Gray"],
  ["slate", "Slate Blue"], ["beige-pink", "Beige Pink"], ["lavender", "Lavender"],
  ["clean-white", "Clean White"],
];

const I18N = {
  en: {
    browse: "Browse", view: "View", print: "Print", filter: "Filter",
    sortName: "Name", sortDate: "Date", sortSize: "Size", thumb: "Thumb",
    favorites: "Favorites", folders: "Folders", addFav: "+ Favorite",
    preview: "Preview", openFolder: "Open folder…", up: "Up", refresh: "Refresh",
    copyTo: "Copy to…", moveTo: "Move to…", rename: "Rename", trash: "Trash",
    newFolder: "New folder", slideshow: "Slideshow", printSel: "Print selected",
    batchConvert: "Batch convert", noImages: "No images in this folder.",
    back: "← Browse", fit: "Fit", saveRotated: "Save rotated copy",
    printLayout: "Print layout", printOptions: "Printer options",
    paper: "Paper size", orientation: "Orientation", portrait: "Portrait",
    landscape: "Landscape", copies: "Copies", cropFit: "Crop to fill cell",
    cancel: "Cancel", ok: "OK", selectFirst: "Select photos first.",
    items: "items", selected: "selected", total: "total",
    copyTitle: "Copy to folder", moveTitle: "Move to folder",
    renameTitle: "Rename", newFolderTitle: "New folder name",
    trashTitle: "Move to trash?", trashMsg: "selected photo(s) go to the trash.",
    done: "Done", failed: "Failed", working: "Working…",
    batchTitle: "Batch convert selected",
    maxDim: "Max size (longest side, px, 0 = original)",
    format: "Format", keepFormat: "Keep original",
    quality: "JPEG quality", watermark: "Watermark text (ASCII, empty = none)",
    destFolder: "Save folder", noOverwrite: "Originals are never overwritten.",
    convert: "Convert", converting: "Converting",
    open: "Open", printThis: "Print", addFavorite: "Add folder to favorites",
    removeFavorite: "Remove favorite",
    layoutFull: "Full page", layoutContact: "Contact sheet",
    perPage: "per page", pages: "page(s)", photos: "photo(s)",
    savedRotated: "Saved rotated copy", exifNone: "No EXIF",
    camera: "Camera", taken: "Taken",
    drives: "Drives", go: "Go", search: "Search", scan: "Scan", cache: "Cache",
    fullscreen: "Fullscreen", exitFullscreen: "Exit fullscreen",
    searchTitle: "Search images", searchName: "File name contains",
    searchExt: "Format", anyFormat: "Any", dateFrom: "Date from", dateTo: "Date to",
    sizeMin: "Min size (MB)", sizeMax: "Max size (MB)",
    recursive: "Include sub-folders", searching: "Searching",
    searchDone: "Search results", truncated: "too many, first 5000 shown",
    scanTitle: "Folder scan (with sub-folders)", scanning: "Scanning",
    scanImages: "Images", scanFolders: "Folders", scanBytes: "Total size",
    scanErrors: "Unreadable", byFormat: "By format", cancelled: "Cancelled",
    cacheTitle: "Thumbnail cache", cacheFiles: "Cached thumbnails",
    cacheBytes: "Cache size", cacheLimit: "Cache limit (files)",
    cacheClear: "Clear cache", cachePrewarm: "Pre-build this folder",
    cacheCleared: "Cache cleared", prewarming: "Building thumbnails",
    save: "Save", close: "Close", showHidden: "Hidden", root: "Root (/)",
  },
  ko: {
    browse: "탐색", view: "보기", print: "인쇄", filter: "필터",
    sortName: "이름", sortDate: "날짜", sortSize: "크기", thumb: "썸네일",
    favorites: "즐겨찾기", folders: "폴더", addFav: "+ 즐겨찾기",
    preview: "미리보기", openFolder: "폴더 열기…", up: "위", refresh: "새로고침",
    copyTo: "복사…", moveTo: "이동…", rename: "이름변경", trash: "휴지통",
    newFolder: "새 폴더", slideshow: "슬라이드쇼", printSel: "선택 인쇄",
    batchConvert: "일괄 변환", noImages: "이 폴더에 이미지가 없어요.",
    back: "← 탐색", fit: "맞춤", saveRotated: "회전 복사본 저장",
    printLayout: "인쇄 레이아웃", printOptions: "인쇄 옵션",
    paper: "용지 크기", orientation: "방향", portrait: "세로",
    landscape: "가로", copies: "매수", cropFit: "칸에 꽉 차게 자르기",
    cancel: "취소", ok: "확인", selectFirst: "사진을 먼저 선택하세요.",
    items: "개", selected: "선택", total: "전체",
    copyTitle: "복사할 폴더", moveTitle: "이동할 폴더",
    renameTitle: "이름변경", newFolderTitle: "새 폴더 이름",
    trashTitle: "휴지통으로 보낼까요?", trashMsg: "선택한 사진을 휴지통으로 보내요.",
    done: "완료", failed: "실패", working: "작업 중…",
    batchTitle: "선택 사진 일괄 변환",
    maxDim: "최대 크기 (긴 쪽 px, 0 = 원본)",
    format: "형식", keepFormat: "원본 유지",
    quality: "JPEG 품질", watermark: "워터마크 글자 (영문/숫자, 비우면 없음)",
    destFolder: "저장 폴더", noOverwrite: "원본은 덮어쓰지 않아요.",
    convert: "변환", converting: "변환 중",
    open: "열기", printThis: "인쇄", addFavorite: "폴더 즐겨찾기 추가",
    removeFavorite: "즐겨찾기 제거",
    layoutFull: "한 장 가득", layoutContact: "여러 장 모아찍기",
    perPage: "장/페이지", pages: "페이지", photos: "장",
    savedRotated: "회전 복사본 저장됨", exifNone: "EXIF 없음",
    camera: "카메라", taken: "촬영",
    drives: "드라이브", go: "이동", search: "검색", scan: "스캔", cache: "캐시",
    fullscreen: "전체화면", exitFullscreen: "전체화면 해제",
    searchTitle: "이미지 검색", searchName: "파일 이름 포함",
    searchExt: "형식", anyFormat: "전체", dateFrom: "날짜부터", dateTo: "날짜까지",
    sizeMin: "최소 크기 (MB)", sizeMax: "최대 크기 (MB)",
    recursive: "하위 폴더 포함", searching: "검색 중",
    searchDone: "검색 결과", truncated: "너무 많아 처음 5000개만 표시",
    scanTitle: "폴더 스캔 (하위 폴더 포함)", scanning: "스캔 중",
    scanImages: "이미지", scanFolders: "폴더", scanBytes: "전체 용량",
    scanErrors: "읽을 수 없음", byFormat: "형식별", cancelled: "취소됨",
    cacheTitle: "썸네일 캐시", cacheFiles: "캐시된 썸네일",
    cacheBytes: "캐시 용량", cacheLimit: "캐시 상한 (파일 수)",
    cacheClear: "캐시 비우기", cachePrewarm: "이 폴더 미리 만들기",
    cacheCleared: "캐시 비움", prewarming: "썸네일 만드는 중",
    save: "저장", close: "닫기", showHidden: "숨김", root: "루트 (/)",
  },
};

const $ = (s) => document.querySelector(s);
const store = {
  get(k, d) { try { const v = localStorage.getItem("omaview." + k); return v == null ? d : JSON.parse(v); } catch { return d; } },
  set(k, v) { try { localStorage.setItem("omaview." + k, JSON.stringify(v)); } catch {} },
};

const state = {
  lang: store.get("lang", "en"),
  theme: store.get("theme", "dark-gray"),
  dir: store.get("dir", ""),
  favorites: store.get("favorites", []),
  images: [],          // all images in current folder
  view: [],            // filtered
  selected: new Set(), // paths
  anchor: -1,
  sort: store.get("sort", "name"),
  desc: store.get("desc", false),
  thumb: store.get("thumb", 144),
  viewerIdx: -1,
  zoom: 0,             // 0 = fit, else scale factor vs fit
  rotation: 0,
  panX: 0, panY: 0,
  slideshow: null,
  printLayout: "contact9",
  showHidden: store.get("showHidden", false),
};
const t = (k) => (I18N[state.lang] && I18N[state.lang][k]) || I18N.en[k] || k;
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const fmtSize = (n) => n >= 1e9 ? (n / 1e9).toFixed(2) + " GB" : n >= 1e6 ? (n / 1e6).toFixed(1) + " MB" : n >= 1e3 ? (n / 1e3).toFixed(0) + " KB" : n + " B";
const fmtDate = (sec) => sec ? new Date(sec * 1000).toLocaleString(state.lang === "ko" ? "ko-KR" : "en-GB") : "-";
const parentDir = (p) => p.replace(/\/+$/, "").split("/").slice(0, -1).join("/") || "/";

/* ---------- demo data (browser preview / screenshots only) ---------- */
function demoImage(seed, w, h) {
  const c = document.createElement("canvas"); c.width = w; c.height = h;
  const x = c.getContext("2d");
  const hues = [210, 160, 25, 340, 265, 95, 190, 45];
  const hue = hues[seed % hues.length];
  const g = x.createLinearGradient(0, 0, 0, h);
  g.addColorStop(0, `hsl(${hue},70%,72%)`); g.addColorStop(1, `hsl(${hue + 40},60%,38%)`);
  x.fillStyle = g; x.fillRect(0, 0, w, h);
  x.fillStyle = "rgba(255,235,180,.95)";
  x.beginPath(); x.arc(w * (0.25 + (seed % 5) * 0.13), h * 0.3, Math.min(w, h) * 0.13, 0, 7); x.fill();
  x.fillStyle = `hsl(${hue + 90},45%,30%)`;
  x.beginPath(); x.moveTo(0, h); x.lineTo(w * 0.42, h * 0.42); x.lineTo(w * 0.75, h); x.closePath(); x.fill();
  x.fillStyle = `hsl(${hue + 120},40%,22%)`;
  x.beginPath(); x.moveTo(w * 0.35, h); x.lineTo(w * 0.72, h * 0.55); x.lineTo(w, h); x.closePath(); x.fill();
  x.fillStyle = "rgba(255,255,255,.9)";
  x.font = `bold ${Math.max(14, w / 14)}px sans-serif`;
  x.fillText("OMA " + (seed + 1), 14, h - 16);
  return c.toDataURL("image/jpeg", 0.85);
}
const DEMO_IMAGES = [];
if (DEMO) {
  for (let i = 0; i < 36; i++) {
    const port = i % 5 === 3;
    DEMO_IMAGES.push({
      name: `photo_${String(i + 1).padStart(3, "0")}.jpg`,
      path: `/home/z/Pictures/photo_${String(i + 1).padStart(3, "0")}.jpg`,
      size: 900000 + i * 137000, mtime: 1766000000 + i * 86400,
      width: port ? 3000 : 4000, height: port ? 4000 : 3000, ext: "jpg",
      _seed: i, _port: port,
    });
  }
}
async function backend(cmd, args) {
  if (invoke) return invoke(cmd, args);
  // Demo fallbacks so the layout can be previewed in a browser.
  const a = args || {};
  switch (cmd) {
    case "places": return [{ name: "Pictures", path: "/home/z/Pictures" }, { name: "Home", path: "/home/z" }];
    case "home": return "/home/z";
    case "list_dirs": {
      const demoTree = {
        "/": [["etc", true], ["home", true], ["media", true], ["mnt", true], ["usr", true]],
        "/home": [["z", true]],
        "/home/z": [[".config", true], ["Downloads", false], ["Pictures", true]],
        "/home/z/Pictures": [["2026", false], ["Travel", false]],
        "/mnt": [["data", true]],
        "/mnt/data": [["photos", true]],
        "/media": [["bufflo", true]],
        "/media/bufflo": [["My Disk", true]],
      };
      const kids = demoTree[a.dir] || [["2026", false], ["Travel", false]];
      return kids
        .filter(([name]) => a.showHidden || !name.startsWith("."))
        .map(([name, has_children]) => ({
          name, has_children,
          path: (a.dir === "/" ? "" : a.dir) + "/" + name,
        }));
    }
    case "list_images": {
      const v = DEMO_IMAGES.slice();
      if (a.sort === "size") v.sort((x, y) => x.size - y.size);
      else if (a.sort === "date") v.sort((x, y) => x.mtime - y.mtime);
      else v.sort((x, y) => x.name.localeCompare(y.name));
      if (a.desc) v.reverse();
      return v;
    }
    case "thumbnail": case "preview": {
      const img = DEMO_IMAGES.find((i) => i.path === a.path) || DEMO_IMAGES[0];
      const max = a.size || a.max || 320;
      return demoImage(img._seed, img._port ? max * 0.75 : max, img._port ? max : max * 0.75);
    }
    case "exif_info": return { make: "OMA", model: "DemoCam X1", datetime: "2026:12:22 10:30:00", iso: "200", fnumber: "f/2.8", exposure: "1/250s", focal: "35mm" };
    case "memory_usage": return 0;
    case "drives": return [
      { name: "Root (/)", path: "/", kind: "ext4" },
      { name: "Home", path: "/home/z", kind: "home" },
      { name: "data", path: "/mnt/data", kind: "ext4" },
      { name: "My Disk", path: "/media/bufflo/My Disk", kind: "vfat" },
    ];
    case "job_status": return { done: 0, total: 0, current: "", cancelled: false };
    case "cancel_job": return null;
    case "scan_folder": return {
      root: a.dir, folders: 12, images: 128, bytes: 456_000_000, errors: 0,
      cancelled: false,
      by_ext: [{ ext: "jpg", count: 110, bytes: 420_000_000 },
               { ext: "png", count: 18, bytes: 36_000_000 }],
    };
    case "search_images": {
      const q = (a.opts.query || "").toLowerCase();
      const items = DEMO_IMAGES.filter((i) => !q || i.name.includes(q));
      return { items, scanned_folders: 12, scanned_images: 128, cancelled: false, truncated: false };
    }
    case "cache_stats": return { dir: "/home/z/.cache/omaview/thumbs", files: 1234, bytes: 48_000_000, limit: 4000 };
    case "clear_cache": return 1234;
    case "set_cache_limit": return { dir: "/home/z/.cache/omaview/thumbs", files: 1234, bytes: 48_000_000, limit: a.limit };
    case "prewarm_cache": return { done: DEMO_IMAGES.length, failed: 0, cancelled: false };
    default: return a.destDir ? a.destDir + "/done" : "ok";
  }
}

/* ---------- job popup (common progress/status card) ---------- */
function jobPopup(title) {
  return window.OMAProgress.start(title);
}

/* Run one backend op per selected file with a progress popup. */
async function runOnSelected(title, fn, after) {
  const paths = [...state.selected];
  if (!paths.length) { setStatus(t("selectFirst")); return; }
  const job = jobPopup(title);
  let ok = 0; const fails = [];
  for (let i = 0; i < paths.length; i++) {
    job.progress(i, paths.length, paths[i].split("/").pop());
    try { await fn(paths[i]); ok++; }
    catch (e) { fails.push(paths[i].split("/").pop() + ": " + e); }
  }
  if (fails.length) job.fail(`${ok}/${paths.length} · ` + fails.slice(0, 3).join(" / "));
  else job.done(`${t("done")} · ${ok} ${t("photos")}`);
  if (after) await after();
}

/* ---------- modal helpers ---------- */
function modal(title, bodyHtml, buttons) {
  return new Promise((resolve) => {
    const m = $("#modal");
    $("#modalTitle").textContent = title;
    $("#modalBody").innerHTML = bodyHtml;
    const btns = $("#modalBtns");
    btns.innerHTML = "";
    const close = (v) => { m.classList.add("hidden"); resolve(v); };
    for (const b of buttons) {
      const btn = document.createElement("button");
      btn.textContent = b.label;
      if (b.primary) btn.className = "primary";
      btn.onclick = () => close(b.value);
      btns.appendChild(btn);
    }
    m.classList.remove("hidden");
    const inp = $("#modalBody input");
    if (inp) { inp.focus(); inp.select(); }
  });
}
async function promptText(title, initial) {
  const v = await modal(title,
    `<input type="text" id="modalInput" value="${esc(initial || "")}">`,
    [{ label: t("cancel"), value: null }, { label: t("ok"), value: "ok", primary: true }]);
  if (v !== "ok") return null;
  const val = $("#modalInput").value.trim();
  return val || null;
}
/* Folder picker: places + favorites + tree walk, returns path or null. */
async function pickFolder(title) {
  const places = await backend("places").catch(() => []);
  const roots = [...places.map((p) => p.path), ...state.favorites.map((f) => f.path)];
  let cur = state.dir || (places[0] && places[0].path) || "/";
  const body = `<div id="pickCur" style="color:var(--muted)"></div>
    <div class="pickList" id="pickList"></div>
    <input type="text" id="pickPath">`;
  const promise = modal(title, body,
    [{ label: t("cancel"), value: null }, { label: t("ok"), value: "ok", primary: true }]);
  const render = async () => {
    $("#pickCur").textContent = cur;
    $("#pickPath").value = cur;
    const list = $("#pickList");
    list.innerHTML = "";
    const add = (label, path) => {
      const d = document.createElement("div");
      d.textContent = label;
      if (path === cur) d.className = "active";
      d.onclick = () => { cur = path; render(); };
      list.appendChild(d);
    };
    add("⬆ ..", parentDir(cur));
    for (const r of [...new Set(roots)]) add("★ " + r, r);
    try {
      for (const d of await backend("list_dirs", { dir: cur, showHidden: state.showHidden })) add("📁 " + d.name, d.path);
    } catch {}
  };
  render();
  const v = await promise;
  if (v !== "ok") return null;
  return $("#pickPath").value.trim() || cur;
}

function setStatus(msg) { $("#statusText").textContent = msg; }
function updateStatus() {
  const total = state.images.reduce((s, i) => s + i.size, 0);
  setStatus(`${state.view.length} ${t("items")} · ${t("selected")} ${state.selected.size} · ${t("total")} ${fmtSize(total)}`);
}

/* ---------- folder tree + favorites ---------- */
async function renderFavorites() {
  const box = $("#favList");
  box.innerHTML = "";
  const places = await backend("places").catch(() => []);
  const all = [...places, ...state.favorites];
  const seen = new Set();
  for (const f of all) {
    if (seen.has(f.path)) continue;
    seen.add(f.path);
    const d = document.createElement("div");
    d.className = "fav" + (f.path === state.dir ? " active" : "");
    d.textContent = "★ " + f.name;
    d.title = f.path;
    d.onclick = () => openFolder(f.path);
    d.oncontextmenu = (e) => {
      e.preventDefault();
      showCtx(e, [{ label: t("removeFavorite"), fn: () => {
        state.favorites = state.favorites.filter((x) => x.path !== f.path);
        store.set("favorites", state.favorites); renderFavorites();
      } }]);
    };
    box.appendChild(d);
  }
}

async function renderTree() {
  const tree = $("#tree");
  tree.innerHTML = "";
  // v3: the tree is rooted at "/" so every drive/folder is reachable.
  // Home stays in Favorites/places above, it is not the tree root.
  const root = await makeNode(t("root"), "/", true);
  tree.appendChild(root);
  if (state.dir) await revealInTree(state.dir);
}
function treeWrap(path) {
  return document.querySelector(`#tree .treeWrap[data-path="${CSS.escape(path)}"]`);
}
/* Expand ancestors of `path` in the root tree and highlight it, so
   clicking a drive (or favorite / typed path) opens its folder tree. */
async function revealInTree(path) {
  if (!path || !path.startsWith("/")) return;
  const parts = path.split("/").filter(Boolean);
  let cur = "/";
  for (let i = 0; i <= parts.length; i++) {
    const wrap = treeWrap(cur);
    if (!wrap) return;
    if (i < parts.length) await wrap._expand();
    else {
      wrap.querySelector(".treeNode").scrollIntoView({ block: "nearest" });
    }
    if (i < parts.length) cur = (cur === "/" ? "" : cur) + "/" + parts[i];
  }
}
async function makeNode(name, path, open) {
  const wrap = document.createElement("div");
  wrap.className = "treeWrap";
  wrap.dataset.path = path;
  const row = document.createElement("div");
  row.className = "treeNode" + (path === state.dir ? " active" : "");
  row.innerHTML = `<span class="tw">${open ? "▾" : "▸"}</span>📁 ${esc(name)}`;
  row.title = path;
  const kids = document.createElement("div");
  kids.className = "treeKids";
  let loaded = false;
  const load = async () => {
    if (loaded) return;
    loaded = true;
    try {
      for (const d of await backend("list_dirs", { dir: path, showHidden: state.showHidden })) {
        kids.appendChild(await makeNode(d.name, d.path, false));
      }
    } catch {}
  };
  wrap._expand = async () => {
    kids.style.display = "";
    row.querySelector(".tw").textContent = "▾";
    await load();
  };
  wrap._collapse = () => {
    kids.style.display = "none";
    row.querySelector(".tw").textContent = "▸";
  };
  row.onclick = async (e) => {
    if (e.target.classList.contains("tw")) {
      const nowOpen = kids.style.display !== "none" && loaded;
      if (nowOpen) wrap._collapse();
      else await wrap._expand();
      return;
    }
    openFolder(path);
  };
  wrap.append(row, kids);
  if (open) await load();
  else kids.style.display = "none";
  return wrap;
}

/* ---------- grid with lazy thumbnails ---------- */
const thumbCache = new Map();       // path+size -> data URL (capped)
const THUMB_MEM_CAP = 300;
let thumbQueue = [], thumbRunning = 0;
const THUMB_CONCURRENT = 6;
function pumpThumbs() {
  while (thumbRunning < THUMB_CONCURRENT && thumbQueue.length) {
    const job = thumbQueue.shift();
    thumbRunning++;
    job().finally(() => { thumbRunning--; pumpThumbs(); });
  }
}
function loadThumb(imgEl, path) {
  const key = path + "@" + state.thumb;
  if (thumbCache.has(key)) { imgEl.src = thumbCache.get(key); return; }
  thumbQueue.push(async () => {
    if (!imgEl.isConnected) return;
    try {
      const url = await backend("thumbnail", { path, size: Math.min(512, state.thumb * 2) });
      if (thumbCache.size >= THUMB_MEM_CAP) thumbCache.delete(thumbCache.keys().next().value);
      thumbCache.set(key, url);
      if (imgEl.isConnected) imgEl.src = url;
    } catch { imgEl.alt = "⚠"; }
  });
  pumpThumbs();
}
const thumbObserver = new IntersectionObserver((entries) => {
  for (const e of entries) {
    if (e.isIntersecting) {
      thumbObserver.unobserve(e.target);
      loadThumb(e.target.querySelector("img"), e.target.dataset.path);
    }
  }
}, { root: null, rootMargin: "300px" });

async function openFolder(dir) {
  state.dir = dir;
  store.set("dir", dir);
  state.selected.clear();
  state.anchor = -1;
  $("#pathInput").value = dir;
  $("#pathInput").title = dir;
  document.querySelectorAll("#driveList .drive").forEach((d) =>
    d.classList.toggle("active", d.title === dir));
  const loadJob = jobPopup(t("folders"));
  loadJob.indeterminate(dir);
  try {
    state.images = await backend("list_images", { dir, sort: state.sort, desc: state.desc });
    loadJob.done(`${state.images.length} ${t("items")} · ${dir}`);
  } catch (e) {
    state.images = [];
    setStatus(String(e));
    loadJob.fail(String(e));
  }
  applyFilter();
  renderFavorites();
  document.querySelectorAll(".treeNode").forEach((n) =>
    n.classList.toggle("active", n.title === dir));
  for (const id of ["#btnUp", "#btnUpSide"]) {
    const b = $(id);
    if (b) b.disabled = dir === "/";
  }
  showView("browse");
  // Expand the root tree down to this folder (drive/favorite/path jumps).
  revealInTree(dir).then(() => {
    document.querySelectorAll(".treeNode").forEach((n) =>
      n.classList.toggle("active", n.title === dir));
  }).catch(() => {});
}

function applyFilter() {
  const q = $("#filter").value.trim().toLowerCase();
  state.view = q ? state.images.filter((i) => i.name.toLowerCase().includes(q)) : state.images.slice();
  renderGrid();
}

function renderGrid() {
  const grid = $("#grid");
  grid.style.setProperty("--thumb", state.thumb + "px");
  grid.innerHTML = "";
  thumbQueue = [];
  $("#gridEmpty").classList.toggle("hidden", state.view.length > 0);
  const frag = document.createDocumentFragment();
  state.view.forEach((img, idx) => {
    const cell = document.createElement("div");
    cell.className = "cell" + (state.selected.has(img.path) ? " sel" : "");
    cell.dataset.path = img.path;
    cell.innerHTML = `<div class="thumbBox"><img alt=""></div>
      <div class="nm" title="${esc(img.path)}">${esc(img.name)}</div>
      <div class="mt">${img.width ? img.width + "×" + img.height + " · " : ""}${fmtSize(img.size)}</div>`;
    cell.onclick = (e) => selectCell(idx, e);
    cell.ondblclick = () => openViewer(idx);
    cell.oncontextmenu = (e) => {
      e.preventDefault();
      if (!state.selected.has(img.path)) selectCell(idx, {});
      showCtx(e, [
        { label: t("open"), fn: () => openViewer(idx) },
        { label: t("batchConvert"), fn: batchConvert },
        { label: t("printThis"), fn: () => showView("print") },
        { label: t("copyTo"), fn: () => copyMove("copy") },
        { label: t("moveTo"), fn: () => copyMove("move") },
        { label: t("rename"), fn: renameSelected },
        { label: t("trash"), fn: trashSelected },
      ]);
    };
    frag.appendChild(cell);
    thumbObserver.observe(cell);
  });
  grid.appendChild(frag);
  updateStatus();
  updatePreview();
}

function selectCell(idx, e) {
  const img = state.view[idx];
  if (!img) return;
  if (e.shiftKey && state.anchor >= 0) {
    const [a, b] = [Math.min(state.anchor, idx), Math.max(state.anchor, idx)];
    if (!e.ctrlKey && !e.metaKey) state.selected.clear();
    for (let i = a; i <= b; i++) state.selected.add(state.view[i].path);
  } else if (e.ctrlKey || e.metaKey) {
    state.selected.has(img.path) ? state.selected.delete(img.path) : state.selected.add(img.path);
    state.anchor = idx;
  } else {
    state.selected.clear();
    state.selected.add(img.path);
    state.anchor = idx;
  }
  document.querySelectorAll("#grid .cell").forEach((c, i) =>
    c.classList.toggle("sel", state.selected.has(state.view[i].path)));
  updateStatus();
  updatePreview();
}

async function updatePreview() {
  const first = state.view.find((i) => state.selected.has(i.path)) || state.view[0];
  const imgEl = $("#previewImg"), info = $("#previewInfo");
  if (!first) { imgEl.removeAttribute("src"); info.textContent = ""; return; }
  try { imgEl.src = await backend("preview", { path: first.path, max: 640 }); } catch {}
  let ex = {};
  try { ex = await backend("exif_info", { path: first.path }); } catch {}
  const rows = [
    `<b>${esc(first.name)}</b>`,
    `${first.width || "?"}×${first.height || "?"} · ${fmtSize(first.size)}`,
    fmtDate(first.mtime),
  ];
  if (ex.make || ex.model) rows.push(`${t("camera")}: ${esc([ex.make, ex.model].filter(Boolean).join(" "))}`);
  if (ex.datetime) rows.push(`${t("taken")}: ${esc(ex.datetime)}`);
  const shot = [ex.iso ? "ISO " + ex.iso : "", ex.fnumber || "", ex.exposure || "", ex.focal || ""].filter(Boolean).join(" · ");
  if (shot) rows.push(esc(shot));
  info.innerHTML = rows.join("<br>");
}

/* ---------- context menu ---------- */
function showCtx(e, items) {
  const m = $("#ctxMenu");
  m.innerHTML = "";
  for (const it of items) {
    const d = document.createElement("div");
    d.textContent = it.label;
    d.onclick = () => { m.classList.add("hidden"); it.fn(); };
    m.appendChild(d);
  }
  m.classList.remove("hidden");
  m.style.left = Math.min(e.clientX, innerWidth - 200) + "px";
  m.style.top = Math.min(e.clientY, innerHeight - items.length * 34 - 10) + "px";
}
document.addEventListener("click", () => $("#ctxMenu").classList.add("hidden"));

/* ---------- file operations ---------- */
async function copyMove(kind) {
  if (!state.selected.size) return setStatus(t("selectFirst"));
  const dest = await pickFolder(kind === "copy" ? t("copyTitle") : t("moveTitle"));
  if (!dest) return;
  await runOnSelected(kind === "copy" ? t("copyTo") : t("moveTo"),
    (p) => backend(kind === "copy" ? "copy_to" : "move_to", { src: p, destDir: dest }),
    () => openFolder(state.dir));
}
async function renameSelected() {
  const paths = [...state.selected];
  if (paths.length !== 1) return setStatus(t("selectFirst"));
  const cur = paths[0].split("/").pop();
  const name = await promptText(t("renameTitle"), cur);
  if (!name || name === cur) return;
  const job = jobPopup(t("rename"));
  try {
    await backend("rename", { path: paths[0], newName: name });
    job.done(t("done") + " · " + name);
    await openFolder(state.dir);
  } catch (e) { job.fail(String(e)); }
}
async function trashSelected() {
  if (!state.selected.size) return setStatus(t("selectFirst"));
  const v = await modal(t("trashTitle"),
    `<div>${state.selected.size} ${t("trashMsg")}</div>`,
    [{ label: t("cancel"), value: null }, { label: t("trash"), value: "ok", primary: true }]);
  if (v !== "ok") return;
  await runOnSelected(t("trash"), (p) => backend("trash", { path: p }),
    () => openFolder(state.dir));
}
async function mkdirHere() {
  const name = await promptText(t("newFolderTitle"), "");
  if (!name) return;
  const job = jobPopup(t("newFolder"));
  try {
    const made = await backend("mkdir", { parent: state.dir, name });
    job.done(t("done") + " · " + made);
    renderTree();
  } catch (e) { job.fail(String(e)); }
}

/* ---------- batch convert ---------- */
async function batchConvert() {
  if (!state.selected.size) return setStatus(t("selectFirst"));
  const body = `
    <div>${state.selected.size} ${t("photos")} · ${t("noOverwrite")}</div>
    <label>${t("maxDim")}<input type="number" id="bcMax" value="1920" min="0" step="10"></label>
    <label>${t("format")}
      <select id="bcFmt">
        <option value="">${t("keepFormat")}</option>
        <option value="jpg" selected>JPEG (.jpg)</option>
        <option value="png">PNG (.png)</option>
        <option value="webp">WebP (.webp)</option>
      </select></label>
    <label>${t("quality")}<input type="number" id="bcQ" value="88" min="1" max="100"></label>
    <label>${t("watermark")}<input type="text" id="bcWm" placeholder="OMA"></label>
    <label>${t("destFolder")}<input type="text" id="bcDest" value="${esc(state.dir)}/converted"></label>`;
  const v = await modal(t("batchTitle"), body,
    [{ label: t("cancel"), value: null }, { label: t("convert"), value: "ok", primary: true }]);
  if (v !== "ok") return;
  const opts = {
    max_dim: Math.max(0, parseInt($("#bcMax").value, 10) || 0),
    format: $("#bcFmt").value,
    quality: Math.min(100, Math.max(1, parseInt($("#bcQ").value, 10) || 88)),
    watermark: $("#bcWm").value.trim(),
  };
  const dest = $("#bcDest").value.trim();
  if (!dest) return;
  await runOnSelected(t("converting"),
    (p) => backend("convert_image", { src: p, destDir: dest, opts }),
    () => openFolder(state.dir));
}

/* ---------- single-image viewer + filmstrip ---------- */
function showView(name) {
  $("#browseView").classList.toggle("hidden", name !== "browse");
  $("#viewerView").classList.toggle("hidden", name !== "view");
  $("#printView").classList.toggle("hidden", name !== "print");
  $("#tabBrowse").classList.toggle("active", name === "browse");
  $("#tabView").classList.toggle("active", name === "view");
  $("#tabPrint").classList.toggle("active", name === "print");
  if (name !== "view") stopSlideshow();
  if (name === "print") renderPrint();
}

async function openViewer(idx) {
  if (!state.view.length) return;
  state.viewerIdx = Math.max(0, Math.min(idx, state.view.length - 1));
  state.zoom = 0; state.rotation = 0; state.panX = 0; state.panY = 0;
  showView("view");
  renderFilmstrip();
  await showStage();
}
async function showStage() {
  const img = state.view[state.viewerIdx];
  if (!img) return;
  $("#vCounter").textContent = `${state.viewerIdx + 1} / ${state.view.length}`;
  $("#vName").textContent = img.name;
  applyTransform();
  try {
    $("#stageImg").src = await backend("preview", { path: img.path, max: 2048 });
  } catch (e) { setStatus(String(e)); }
  document.querySelectorAll("#filmstrip .film").forEach((f, i) =>
    f.classList.toggle("sel", i === state.viewerIdx));
  const sel = document.querySelector("#filmstrip .film.sel");
  if (sel) sel.scrollIntoView({ inline: "center", block: "nearest" });
}
function applyTransform() {
  const el = $("#stageImg");
  const z = state.zoom || 1;
  el.style.transform = `translate(${state.panX}px,${state.panY}px) scale(${z}) rotate(${state.rotation}deg)`;
  $("#vZoomLabel").textContent = state.zoom ? Math.round(state.zoom * 100) + "%" : t("fit");
}
function stepViewer(d) {
  if (!state.view.length) return;
  state.viewerIdx = (state.viewerIdx + d + state.view.length) % state.view.length;
  state.zoom = 0; state.rotation = 0; state.panX = 0; state.panY = 0;
  showStage();
}
function renderFilmstrip() {
  const strip = $("#filmstrip");
  strip.innerHTML = "";
  state.view.forEach((img, i) => {
    const d = document.createElement("div");
    d.className = "film" + (i === state.viewerIdx ? " sel" : "");
    d.innerHTML = `<img alt="">`;
    d.title = img.name;
    d.onclick = () => { state.viewerIdx = i; state.zoom = 0; state.rotation = 0; showStage(); };
    strip.appendChild(d);
    loadThumb(d.querySelector("img"), img.path);
  });
}
function startSlideshow() {
  stopSlideshow();
  if (state.viewerIdx < 0) state.viewerIdx = 0;
  showView("view");
  renderFilmstrip();
  showStage();
  state.slideshow = setInterval(() => stepViewer(1), 3000);
  if (!document.fullscreenElement && $("#viewerView").requestFullscreen) {
    $("#viewerView").requestFullscreen().catch(() => {});
  }
  setStatus(t("slideshow") + " ▶");
}
function stopSlideshow() {
  if (state.slideshow) { clearInterval(state.slideshow); state.slideshow = null; }
}

/* ---------- print layout ---------- */
const LAYOUTS = [
  { id: "full", cols: 1, rows: 1 },
  { id: "contact4", cols: 2, rows: 2 },
  { id: "contact9", cols: 3, rows: 3 },
  { id: "contact12", cols: 3, rows: 4 },
  { id: "contact20", cols: 4, rows: 5 },
];
const PAPER = { A4: [210, 297], A3: [297, 420], Letter: [216, 279], Legal: [216, 356] };
function printPhotos() {
  const sel = state.view.filter((i) => state.selected.has(i.path));
  return sel.length ? sel : state.view.slice(0, 20);
}
async function renderPrint() {
  const list = $("#layoutList");
  list.innerHTML = "";
  for (const l of LAYOUTS) {
    const d = document.createElement("div");
    d.className = "layoutItem" + (l.id === state.printLayout ? " active" : "");
    const name = l.id === "full" ? t("layoutFull") : t("layoutContact") + " " + l.cols * l.rows;
    d.innerHTML = `<div class="lt">${name}</div><div class="ld">${l.cols} × ${l.rows} · ${l.cols * l.rows} ${t("perPage")}</div>`;
    d.onclick = () => { state.printLayout = l.id; renderPrint(); };
    list.appendChild(d);
  }
  const layout = LAYOUTS.find((l) => l.id === state.printLayout) || LAYOUTS[2];
  const [pw, ph] = PAPER[$("#paperSel").value] || PAPER.A4;
  const landscape = $("#orientSel").value === "landscape";
  const sheet = $("#sheet");
  const scale = 2.1;
  sheet.style.width = (landscape ? ph : pw) * scale + "px";
  sheet.style.height = (landscape ? pw : ph) * scale + "px";
  sheet.style.gridTemplateColumns = `repeat(${layout.cols},1fr)`;
  sheet.style.gridTemplateRows = `repeat(${layout.rows},1fr)`;
  sheet.innerHTML = "";
  const photos = printPhotos();
  const per = layout.cols * layout.rows;
  for (const img of photos.slice(0, per)) {
    const cell = document.createElement("div");
    cell.className = "pcell";
    cell.innerHTML = `<img alt="" class="${$("#cropChk").checked ? "crop" : ""}">`;
    sheet.appendChild(cell);
    backend("preview", { path: img.path, max: 900 })
      .then((url) => { cell.querySelector("img").src = url; }).catch(() => {});
  }
  const pages = Math.max(1, Math.ceil(photos.length / per));
  $("#printInfo").textContent =
    `${photos.length} ${t("photos")} · ${pages} ${t("pages")} · ${$("#paperSel").value} ${landscape ? t("landscape") : t("portrait")}`;
}
async function doPrint() {
  const layout = LAYOUTS.find((l) => l.id === state.printLayout) || LAYOUTS[2];
  const per = layout.cols * layout.rows;
  const photos = printPhotos();
  const copies = Math.max(1, parseInt($("#copiesIn").value, 10) || 1);
  const job = jobPopup(t("print"));
  job.progress(0, photos.length, t("working"));
  const area = $("#printArea");
  area.innerHTML = "";
  const [pw, ph] = PAPER[$("#paperSel").value] || PAPER.A4;
  const landscape = $("#orientSel").value === "landscape";
  let style = document.getElementById("pageStyle");
  if (!style) { style = document.createElement("style"); style.id = "pageStyle"; document.head.appendChild(style); }
  style.textContent = `@page{size:${landscape ? ph : pw}mm ${landscape ? pw : ph}mm;margin:10mm}`;
  try {
    const urls = [];
    for (let i = 0; i < photos.length; i++) {
      urls.push(await backend("preview", { path: photos[i].path, max: 1600 }));
      job.progress(i + 1, photos.length, photos[i].name || photos[i].path);
    }
    for (let c = 0; c < copies; c++) {
      for (let s = 0; s < urls.length; s += per) {
        const sheet = document.createElement("div");
        sheet.className = "psheet";
        sheet.style.gridTemplateColumns = `repeat(${layout.cols},1fr)`;
        sheet.style.gridTemplateRows = `repeat(${layout.rows},1fr)`;
        sheet.style.height = (landscape ? pw : ph) - 20 + "mm";
        for (const url of urls.slice(s, s + per)) {
          const cell = document.createElement("div");
          cell.className = "pcell";
          cell.innerHTML = `<img src="${url}" class="${$("#cropChk").checked ? "crop" : ""}">`;
          sheet.appendChild(cell);
        }
        area.appendChild(sheet);
      }
    }
    job.done(t("done"));
    window.print();
  } catch (e) { job.fail(String(e)); }
}


/* ---------- v2: drives / scan / search / cache / fullscreen ---------- */
async function renderDrives() {
  const box = $("#driveList");
  box.innerHTML = "";
  let drives = [];
  try { drives = await backend("drives"); } catch {}
  for (const d of drives) {
    const el = document.createElement("div");
    el.className = "drive" + (d.path === state.dir ? " active" : "");
    el.innerHTML = `💽 ${esc(d.name)}<span class="dk">${esc(d.path)}</span>`;
    el.title = d.path;
    el.onclick = () => openFolder(d.path);
    box.appendChild(el);
  }
}

/* Poll job_status while a long backend job runs; update the popup. */
function pollJob(job, label) {
  let stopped = false;
  const timer = setInterval(async () => {
    if (stopped) return;
    try {
      const st = await backend("job_status");
      if (stopped) return;
      const current = (st.current || "").split("/").slice(-2).join("/") || label;
      job.progress(st.done, st.total || 0, current);
    } catch {}
  }, 300);
  return () => { stopped = true; clearInterval(timer); };
}

async function scanCurrent() {
  if (!state.dir) return;
  const job = jobPopup(t("scanTitle"));
  job.addCancel();
  job.onCancel = () => backend("cancel_job").catch(() => {});
  job.progress(0, 0, t("scanning") + "…");
  const stop = pollJob(job, t("scanning"));
  try {
    const st = await backend("scan_folder", { dir: state.dir });
    stop(); job.removeCancel();
    if (st.cancelled) job.fail(t("cancelled") + ` · ${st.images} ${t("scanImages")}`);
    else job.done(`${st.images} ${t("scanImages")} · ${fmtSize(st.bytes)}`);
    const rows = (st.by_ext || []).map((e) =>
      `<tr><td>.${esc(e.ext)}</td><td>${e.count}</td><td>${fmtSize(e.bytes)}</td></tr>`).join("");
    await modal(t("scanTitle"), `
      <div>${esc(st.root)}</div>
      <table class="statTable">
        <tr><td>${t("scanImages")}</td><td><b>${st.images}</b></td></tr>
        <tr><td>${t("scanFolders")}</td><td>${st.folders}</td></tr>
        <tr><td>${t("scanBytes")}</td><td>${fmtSize(st.bytes)}</td></tr>
        <tr><td>${t("scanErrors")}</td><td>${st.errors}</td></tr>
      </table>
      <div class="sideHead">${t("byFormat")}</div>
      <table class="statTable"><tr><th></th><th>${t("items")}</th><th>${t("sortSize")}</th></tr>${rows}</table>
      ${st.cancelled ? `<div>${t("cancelled")}</div>` : ""}`,
      [{ label: t("close"), value: null, primary: true }]);
  } catch (e) { stop(); job.removeCancel(); job.fail(String(e)); }
}

async function searchCurrent() {
  if (!state.dir) return;
  const exts = ["", "jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "avif", "heic"];
  const body = `
    <div>${esc(state.dir)}</div>
    <label>${t("searchName")}<input type="text" id="sq" placeholder="cat"></label>
    <div class="formRow">
      <label>${t("searchExt")}<select id="sExt">${exts.map((e) =>
        `<option value="${e}">${e ? "." + e : t("anyFormat")}</option>`).join("")}</select></label>
      <label class="check" style="align-self:end"><input type="checkbox" id="sRec" checked>
        <span>${t("recursive")}</span></label>
    </div>
    <div class="formRow">
      <label>${t("dateFrom")}<input type="date" id="sFrom"></label>
      <label>${t("dateTo")}<input type="date" id="sTo"></label>
    </div>
    <div class="formRow">
      <label>${t("sizeMin")}<input type="number" id="sMin" min="0" step="0.1"></label>
      <label>${t("sizeMax")}<input type="number" id="sMax" min="0" step="0.1"></label>
    </div>`;
  const v = await modal(t("searchTitle"), body,
    [{ label: t("cancel"), value: null }, { label: t("search"), value: "ok", primary: true }]);
  if (v !== "ok") return;
  const day = (id, end) => {
    const val = $(id).value;
    if (!val) return 0;
    const d = new Date(val + (end ? "T23:59:59" : "T00:00:00"));
    return Math.floor(d.getTime() / 1000);
  };
  const mb = (id) => Math.round((parseFloat($(id).value) || 0) * 1e6);
  const opts = {
    query: $("#sq").value.trim(),
    ext: $("#sExt").value,
    min_size: mb("#sMin"),
    max_size: mb("#sMax"),
    from_mtime: day("#sFrom", false),
    to_mtime: day("#sTo", true),
    recursive: $("#sRec").checked,
  };
  const job = jobPopup(t("searchTitle"));
  job.addCancel();
  job.onCancel = () => backend("cancel_job").catch(() => {});
  job.progress(0, 0, t("searching") + "…");
  const stop = pollJob(job, t("searching"));
  try {
    const r = await backend("search_images", { dir: state.dir, opts });
    stop(); job.removeCancel();
    state.images = r.items;
    state.selected.clear();
    state.anchor = -1;
    $("#filter").value = "";
    applyFilter();
    showView("browse");
    const note = r.cancelled ? " · " + t("cancelled") : r.truncated ? " · " + t("truncated") : "";
    job.done(`${t("searchDone")} ${r.items.length} ${t("items")}${note}`);
    setStatus(`${t("searchDone")} ${r.items.length} ${t("items")} · ${state.dir}${note}`);
  } catch (e) { stop(); job.removeCancel(); job.fail(String(e)); }
}

async function cacheDialog() {
  let st;
  try { st = await backend("cache_stats"); }
  catch (e) { setStatus(String(e)); return; }
  const body = `
    <div style="color:var(--muted);word-break:break-all">${esc(st.dir)}</div>
    <table class="statTable">
      <tr><td>${t("cacheFiles")}</td><td><b id="cacheFiles">${st.files}</b></td></tr>
      <tr><td>${t("cacheBytes")}</td><td id="cacheBytes">${fmtSize(st.bytes)}</td></tr>
    </table>
    <label>${t("cacheLimit")}<input type="number" id="cacheLimitIn" value="${st.limit}" min="100" max="100000" step="100"></label>
    <div class="formRow">
      <button id="cacheClearBtn">${t("cacheClear")}</button>
      <button id="cachePrewarmBtn">${t("cachePrewarm")}</button>
    </div>`;
  const promise = modal(t("cacheTitle"), body,
    [{ label: t("close"), value: null }, { label: t("save"), value: "save", primary: true }]);
  const refresh = async () => {
    const n = await backend("cache_stats").catch(() => null);
    if (!n) return;
    $("#cacheFiles").textContent = n.files;
    $("#cacheBytes").textContent = fmtSize(n.bytes);
  };
  $("#cacheClearBtn").onclick = async () => {
    const job = jobPopup(t("cacheClear"));
    try {
      const removed = await backend("clear_cache");
      thumbCache.clear();
      job.done(`${t("cacheCleared")} · ${removed}`);
      await refresh();
      renderGrid();
    } catch (e) { job.fail(String(e)); }
  };
  $("#cachePrewarmBtn").onclick = async () => {
    const job = jobPopup(t("prewarming"));
    job.addCancel();
    job.onCancel = () => backend("cancel_job").catch(() => {});
    const stop = pollJob(job, t("prewarming"));
    try {
      const r = await backend("prewarm_cache", { dir: state.dir, size: Math.min(512, state.thumb * 2) });
      stop(); job.removeCancel();
      if (r.cancelled) job.fail(`${t("cancelled")} · ${r.done}`);
      else job.done(`${t("done")} · ${r.done}${r.failed ? " · " + t("failed") + " " + r.failed : ""}`);
      await refresh();
    } catch (e) { stop(); job.removeCancel(); job.fail(String(e)); }
  };
  const v = await promise;
  if (v === "save") {
    const limit = parseInt($("#cacheLimitIn").value, 10);
    if (limit >= 100) {
      const job = jobPopup(t("cacheTitle"));
      try {
        const n = await backend("set_cache_limit", { limit });
        job.done(`${t("cacheLimit")}: ${n.limit}`);
      } catch (e) { job.fail(String(e)); }
    }
  }
}

function toggleFullscreen() {
  if (document.fullscreenElement) {
    document.exitFullscreen().catch(() => {});
  } else {
    const el = $("#viewerView").classList.contains("hidden")
      ? document.documentElement : $("#viewerView");
    if (el.requestFullscreen) el.requestFullscreen().catch((e) => setStatus(String(e)));
  }
}
function paintFullscreenBtn() {
  $("#vFullscreen").textContent = document.fullscreenElement ? t("exitFullscreen") : t("fullscreen");
}

/* ---------- i18n / theme ---------- */
function applyLang() {
  document.documentElement.lang = state.lang;
  document.querySelectorAll("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => { el.placeholder = t(el.dataset.i18nPh); });
  $("#langSel").value = state.lang;
  updateStatus();
}
function applyTheme() {
  document.documentElement.dataset.theme = state.theme;
  $("#themeSel").value = state.theme;
}

/* ---------- wiring ---------- */
function init() {
  const themeSel = $("#themeSel");
  for (const [id, name] of THEMES) {
    const o = document.createElement("option");
    o.value = id; o.textContent = name;
    themeSel.appendChild(o);
  }
  themeSel.onchange = () => { state.theme = themeSel.value; store.set("theme", state.theme); applyTheme(); };
  $("#langSel").onchange = (e) => { state.lang = e.target.value; store.set("lang", state.lang); applyLang(); renderGrid(); };
  applyTheme(); applyLang();
  if (DEMO) $("#demoBadge").classList.remove("hidden");

  $("#tabBrowse").onclick = () => showView("browse");
  $("#tabView").onclick = () => openViewer(state.viewerIdx >= 0 ? state.viewerIdx : 0);
  $("#tabPrint").onclick = () => showView("print");
  $("#filter").oninput = applyFilter;
  $("#sortSel").value = state.sort;
  $("#sortSel").onchange = (e) => { state.sort = e.target.value; store.set("sort", state.sort); openFolder(state.dir); };
  const dirBtn = $("#sortDir");
  const paintDir = () => { dirBtn.textContent = state.desc ? "↓" : "↑"; };
  paintDir();
  dirBtn.onclick = () => { state.desc = !state.desc; store.set("desc", state.desc); paintDir(); openFolder(state.dir); };
  const thumb = $("#thumbSize");
  thumb.value = state.thumb;
  thumb.oninput = () => {
    state.thumb = parseInt(thumb.value, 10);
    store.set("thumb", state.thumb);
    $("#grid").style.setProperty("--thumb", state.thumb + "px");
    document.querySelectorAll("#grid .thumbBox").forEach((b) => { b.style.height = state.thumb + "px"; });
  };
  $("#addFav").onclick = () => {
    if (!state.dir || state.favorites.some((f) => f.path === state.dir)) return;
    state.favorites.push({ name: state.dir.split("/").pop() || state.dir, path: state.dir });
    store.set("favorites", state.favorites);
    renderFavorites();
  };
  $("#btnUp").onclick = () => openFolder(parentDir(state.dir));
  $("#btnUpSide").onclick = () => openFolder(parentDir(state.dir));
  const hiddenChk = $("#showHidden");
  hiddenChk.checked = !!state.showHidden;
  hiddenChk.onchange = async () => {
    state.showHidden = hiddenChk.checked;
    store.set("showHidden", state.showHidden);
    await renderTree();
  };
  $("#btnRefresh").onclick = () => openFolder(state.dir);
  $("#btnOpenFolder").onclick = async () => {
    const dest = await pickFolder(t("openFolder"));
    if (dest) openFolder(dest);
  };
  $("#btnCopy").onclick = () => copyMove("copy");
  $("#btnMove").onclick = () => copyMove("move");
  $("#btnRename").onclick = renameSelected;
  $("#btnTrash").onclick = trashSelected;
  $("#btnMkdir").onclick = mkdirHere;
  $("#btnBatch").onclick = batchConvert;
  $("#btnSlideshow").onclick = startSlideshow;
  $("#btnPrintSel").onclick = () => showView("print");
  $("#btnSearch").onclick = searchCurrent;
  $("#btnScan").onclick = scanCurrent;
  $("#btnCache").onclick = cacheDialog;
  $("#vFullscreen").onclick = toggleFullscreen;
  document.addEventListener("fullscreenchange", paintFullscreenBtn);
  const goPath = () => {
    const v = $("#pathInput").value.trim();
    if (v) openFolder(v);
  };
  $("#pathGo").onclick = goPath;
  $("#pathInput").addEventListener("keydown", (e) => {
    if (e.key === "Enter") goPath();
  });

  $("#vBack").onclick = () => showView("browse");
  $("#vPrev").onclick = () => stepViewer(-1);
  $("#vNext").onclick = () => stepViewer(1);
  $("#vZoomIn").onclick = () => { state.zoom = Math.min(8, (state.zoom || 1) * 1.25); applyTransform(); };
  $("#vZoomOut").onclick = () => { state.zoom = Math.max(0.1, (state.zoom || 1) / 1.25); applyTransform(); };
  $("#vFit").onclick = () => { state.zoom = 0; state.panX = 0; state.panY = 0; applyTransform(); };
  $("#vActual").onclick = () => {
    const img = state.view[state.viewerIdx];
    const stage = $("#stage");
    state.zoom = img && img.width ? Math.max(0.1, img.width / Math.max(1, stage.clientWidth)) : 1;
    applyTransform();
  };
  $("#vRotL").onclick = () => { state.rotation = (state.rotation + 270) % 360; applyTransform(); };
  $("#vRotR").onclick = () => { state.rotation = (state.rotation + 90) % 360; applyTransform(); };
  $("#vRotSave").onclick = async () => {
    const img = state.view[state.viewerIdx];
    if (!img || !state.rotation) return;
    const job = jobPopup(t("saveRotated"));
    try {
      const out = await backend("rotate_save", { path: img.path, degrees: state.rotation });
      job.done(t("savedRotated") + " · " + out.split("/").pop());
    } catch (e) { job.fail(String(e)); }
  };
  $("#vSlideshow").onclick = () => state.slideshow ? stopSlideshow() : startSlideshow();
  const stage = $("#stage");
  stage.onwheel = (e) => {
    e.preventDefault();
    state.zoom = Math.min(8, Math.max(0.1, (state.zoom || 1) * (e.deltaY < 0 ? 1.12 : 0.89)));
    applyTransform();
  };
  let drag = null;
  stage.onpointerdown = (e) => { drag = { x: e.clientX - state.panX, y: e.clientY - state.panY }; stage.classList.add("dragging"); };
  stage.onpointermove = (e) => {
    if (!drag) return;
    state.panX = e.clientX - drag.x; state.panY = e.clientY - drag.y;
    applyTransform();
  };
  stage.onpointerup = stage.onpointerleave = () => { drag = null; stage.classList.remove("dragging"); };
  stage.ondblclick = () => { state.zoom = state.zoom ? 0 : 2; state.panX = 0; state.panY = 0; applyTransform(); };

  $("#paperSel").onchange = renderPrint;
  $("#orientSel").onchange = renderPrint;
  $("#cropChk").onchange = renderPrint;
  $("#copiesIn").onchange = renderPrint;
  $("#btnDoPrint").onclick = doPrint;
  $("#btnPrintBack").onclick = () => showView("browse");

  document.addEventListener("keydown", (e) => {
    if (/INPUT|SELECT|TEXTAREA/.test(document.activeElement.tagName)) return;
    const inViewer = !$("#viewerView").classList.contains("hidden");
    if (e.key === "F11") { e.preventDefault(); toggleFullscreen(); }
    else if (e.key === "Escape") {
      if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
      else { stopSlideshow(); showView("browse"); }
    }
    else if (inViewer && e.key === "ArrowRight") stepViewer(1);
    else if (inViewer && e.key === "ArrowLeft") stepViewer(-1);
    else if (e.key === "Delete") trashSelected();
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "a") {
      e.preventDefault();
      state.view.forEach((i) => state.selected.add(i.path));
      renderGrid();
    }
  });

  (async () => {
    await renderDrives();
    await renderTree();
    const places = await backend("places").catch(() => []);
    const start = state.dir || (places[0] && places[0].path) || await backend("home").catch(() => "/");
    await openFolder(start);
    // Demo deep links for screenshots: #view / #print
    if (location.hash === "#view") openViewer(2);
    if (location.hash === "#scan") scanCurrent();
    if (location.hash === "#cache") cacheDialog();
    if (location.hash === "#print") {
      state.view.slice(0, 9).forEach((i) => state.selected.add(i.path));
      showView("print");
    }
    const mem = await backend("memory_usage").catch(() => 0);
    if (mem) $("#memText").textContent = mem + " MB";
  })();
}
document.addEventListener("DOMContentLoaded", init);
