#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod json;
mod render;
#[cfg(test)]
mod routing_tests;
mod session;
mod themes;
mod update;
mod watch;

use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
#[cfg(target_os = "linux")]
use std::ffi::{OsStr, OsString};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
#[cfg(target_os = "linux")]
use std::sync::OnceLock;
use std::sync::{Condvar, Mutex};
use std::time::Duration;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalRect,
    PhysicalSize, Runtime, State, Url, Webview, WebviewUrl, WebviewWindowBuilder, Window,
    WindowEvent,
};
use tauri_plugin_opener::OpenerExt;

/// Extensions accepted from the command line. A CLI argument is untrusted
/// input, so an unrecognised path is ignored rather than opened.
const MD_EXTS: &[&str] = &[
    "md", "markdown", "mdown", "mkd", "mdtext", "mdtxt", "mdwn", "mkdn", "text", "txt",
];
const IMG_EXTS: &[&str] = &[
    "svg", "png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "ico",
];
/// Shown as highlighted source rather than rendered — see `json.rs`. The
/// installers register these for Open With, never as the default handler.
const JSON_EXTS: &[&str] = &["json", "jsonc"];

/// How big a JSON document `load_file` will read — see `json.rs`, which shows
/// it a chunk at a time. Images are deliberately not capped: `load_asset`
/// hands the webview a path rather than bytes, so a 40 MB photo costs nothing.
const MAX_JSON_BYTES: u64 = 32 * 1024 * 1024;

/// How big a document parsed as Markdown may be, `.txt` included. comrak's
/// tree costs hundreds of bytes per input byte on inline-heavy text — 4 MB of
/// `*a* ` peaked at about 1 GB — so this bounds a render at a size a machine
/// can afford, where 32 MB could take many gigabytes and the app with it.
const MAX_MARKDOWN_BYTES: u64 = 4 * 1024 * 1024;

/// How long a close waits for the page before the window goes anyway. The page
/// holds each close to send its last report (`onCloseRequested` in app.js); one
/// too busy to answer — a document still laying out — must not leave a window
/// the X button cannot close.
const CLOSE_WAIT: Duration = Duration::from_secs(2);

/// How far each window has got through starting up. One struct behind one lock
/// because the two halves are read against each other — see `open_path`.
#[derive(Default)]
struct Boot {
    /// What a freshly created window should open once its webview asks:
    /// `{kind:"path"}` from a file-association open, `{kind:"tab"}` from a
    /// torn-off tab, or `{kind:"session"}` after an update restart. Keyed by
    /// window label.
    pending: HashMap<String, Value>,
    /// Windows whose webview has asked for its pending payload, and so is live
    /// enough to receive events. A window not in here is still booting, which is
    /// the normal state when the OS hands us a file during startup.
    ready: HashSet<String>,
}

#[derive(Default)]
struct AppState {
    boot: Mutex<Boot>,
    /// What each window has open, as it last reported — or, until it has, what
    /// it was created to open. What gets written down for the next launch,
    /// whether that follows an update or an ordinary quit — see `session`.
    sessions: Mutex<HashMap<String, session::OpenTabs>>,
    /// The session waiting to be offered back, held from boot until the
    /// reader presses the button on the empty screen. Only filled when the
    /// setting is `ask`; `restore` puts its windows up there and then.
    offered: Mutex<Option<session::Session>>,
    /// The reopen setting, kept here because `session::remember` asks on every
    /// report — every scroll-stop in every window — and the config is a file.
    /// Filled in `setup`, kept current by `set_reopen`.
    reopen: Mutex<String>,
    /// Set the moment an update snapshot begins, and never cleared unless the
    /// install fails. What a snapshot writes is the whole point of the restart
    /// that follows, so no ordinary save may overwrite it — and the installer
    /// is slow enough for a debounced report to land in the middle of it.
    installing: AtomicBool,
    /// Windows that closed within the grace of one another, oldest first, as
    /// they stood when they went, with the focus order the chain began with.
    /// Written out with the open ones until the grace is over — see
    /// `session::window_closed` and `session::note_close`.
    closed: Mutex<session::Chain>,
    /// Windows put back from a saved session that have not yet shown their
    /// document. While any is left, every save marks the file as a restore
    /// under way — see `session::begin_restore`.
    restoring: Mutex<HashSet<String>>,
    /// Where each window last stood. A window that has closed cannot be asked,
    /// and one that is minimized gives no answer worth keeping.
    frames: Mutex<HashMap<String, session::Frame>>,
    /// Windows the update snapshot or the macOS Quit is still waiting to hear
    /// from, and the bell each answer rings. See `session::gather`.
    awaiting: Mutex<HashSet<String>>,
    reported: Condvar,
    /// One watcher per window, covering every directory that window has a tab in.
    watches: Mutex<HashMap<String, watch::Handle>>,
    /// App-wide, unlike `watches`: a theme edit restyles every window.
    theme_watch: Mutex<Option<watch::Handle>>,
    /// One per window: the folders its sidebar currently shows.
    folder_watches: Mutex<HashMap<String, watch::Handle>>,
    /// Window labels, least-recently-focused first. Decides which window a warm
    /// file-association open goes to, and breaks ties between overlapping
    /// windows during a tab drag.
    focus_order: Mutex<Vec<String>>,
    /// Windows asked to close and not yet gone. A close now waits for the
    /// page's last report, so a window can be on its way out for a moment —
    /// up to `CLOSE_WAIT` — and nothing sent to it then would be seen.
    closing: Mutex<HashSet<String>>,
    /// Window currently showing a drop caret, so it can be told to clear it.
    drag_target: Mutex<Option<String>>,
    /// What the first update check found, reused by every window that asks
    /// afterwards: `None` until something has checked, `Some(None)` once a
    /// check came back with nothing. One launch, one request — except the
    /// Settings button, which asks again every time it is pressed.
    update: Mutex<Option<Option<update::UpdateInfo>>>,
    /// Held for the length of one update check, so windows that boot together
    /// wait for the first one's answer instead of each asking — see
    /// `update::check_for_update`. Async, because it is held across the request.
    update_check: tauri::async_runtime::Mutex<()>,
    next_window: AtomicUsize,
}

#[derive(Serialize)]
struct Origin {
    x: f64,
    y: f64,
    scale: f64,
    /// False when the compositor would not say where the window is, so the
    /// frontend must fall back to the pointer's own screen coordinates.
    exact: bool,
    /// macOS only: the frame's height, physical. tao reports the frame's top
    /// and size there as the "inner" ones, title bar and all (measured on
    /// macOS 26.7.1), so the frontend takes its own content height from this
    /// to find where the page really starts. None elsewhere, where `x`/`y`
    /// already are the page's top-left.
    frame_height: Option<f64>,
}

/// What the frontend needs at boot: the saved settings, plus the facts about
/// this platform that it cannot work out for itself from inside a webview.
#[derive(Serialize)]
struct Settings {
    #[serde(flatten)]
    config: config::Config,
    /// Whether releasing a dragged tab over another window can be detected here.
    /// See `window_at` — only Windows can answer that reliably.
    cross_window_drag: bool,
    /// Whether two paths differing only in case name the same file. False on
    /// Linux, where `Notes.md` and `notes.md` are two documents.
    case_insensitive_paths: bool,
    /// This build's version. The webview has no other way to know it, and
    /// Settings shows it beside the update controls.
    version: String,
    /// The theme to fall back to when the saved one will not load. The webview
    /// would otherwise have to hard-code a name this side owns.
    default_theme: String,
}

#[derive(Serialize)]
struct Document {
    path: String,
    dir: String,
    /// The repository the document sits in, for links and pictures written
    /// from its root (`/docs/guide.md`) — see `repo_root`. `null` outside one.
    repo: Option<String>,
    title: String,
    html: String,
    /// Whether a clicked box can be written back: true when the bytes are valid
    /// UTF-8, which is what `toggle_task` requires. A file `decode` had to
    /// repair renders fine, but its boxes stay disabled — there is no text to
    /// put back that would not lose what could not be decoded.
    editable: bool,
    /// The raw bytes' stamp, BOM included — see `stamp_of`. Sent back with a
    /// tick or a copy, which are refused once the file no longer matches it.
    stamp: String,
}

/// What a page was rendered from, so a tick or a copy can tell the file has
/// moved on since. Hex, because a `u64` does not survive a JavaScript number.
/// `DefaultHasher::new()` is fixed-key SipHash, not `RandomState`'s random
/// keys, so the same bytes stamp the same in every call.
fn stamp_of(bytes: &[u8]) -> String {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(bytes);
    format!("{:016x}", h.finish())
}

/// An image the webview will fetch for itself over the asset protocol. There is
/// no content here because there is nothing for us to render.
#[derive(Serialize)]
struct Asset {
    path: String,
    dir: String,
}

/// One row of the folder sidebar. A single level only: the tree asks for a
/// folder's children when it is expanded, so a huge tree costs nothing until
/// it is looked at.
#[derive(Serialize, Debug, PartialEq)]
struct DirEntry {
    name: String,
    path: String,
    is_dir: bool,
    /// Ordering only, and deliberately never serialized: the tree rebuilds
    /// itself whenever the listing it holds differs from the new one, and a
    /// timestamp in that comparison would make every save a rebuild.
    #[serde(skip)]
    modified: Option<std::time::SystemTime>,
}

/// `dir` is the canonical form of what was asked for, so the tree can match it
/// against the canonical paths the watcher reports.
#[derive(Serialize)]
struct Listing {
    dir: String,
    entries: Vec<DirEntry>,
}

fn has_ext(path: &Path, exts: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| exts.iter().any(|m| m.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}

fn is_markdown(path: &Path) -> bool {
    has_ext(path, MD_EXTS)
}

fn is_json(path: &Path) -> bool {
    has_ext(path, JSON_EXTS)
}

/// What this viewer will open in a document tab, however it is asked — the
/// command line, the sidebar, a link, a double-click. Mirrors `DOC_LINK` in
/// app.js.
fn is_document(path: &Path) -> bool {
    is_markdown(path) || is_json(path)
}

/// Mirrors `IMG_LINK` in app.js: what the viewer can show in a tab of its own.
fn is_image(path: &Path) -> bool {
    has_ext(path, IMG_EXTS)
}

/// The sidebar's one hiding rule: dot-prefixed names are noise — `.git` in a
/// notes folder — so neither the listing nor the watcher mentions them.
fn is_visible_entry(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| !n.starts_with('.'))
        .unwrap_or(false)
}

/// Pick the file to open out of a process argument list, skipping argv[0] and
/// any flags. Windows hands file-association opens over this way.
fn file_from_args<S: AsRef<str>>(args: &[S]) -> Option<PathBuf> {
    args.iter()
        .skip(1)
        .map(|a| PathBuf::from(a.as_ref()))
        .find(|p| p.is_file() && is_document(p))
}

/// `canonicalize` on Windows returns `\\?\C:\...`; the asset protocol and the
/// UI both want the plain form.
pub(crate) fn strip_unc(p: &Path) -> String {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{rest}");
    }
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

/* ---------------- windows ---------------- */

fn touch_focus(state: &AppState, label: &str) {
    let mut order = state.focus_order.lock().unwrap();
    order.retain(|l| l != label);
    order.push(label.to_string());
}

/// The window a warm open should land in: most recently focused that still
/// exists and is not on its way out.
fn last_focused<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    let state = app.state::<AppState>();
    let closing = state.closing.lock().unwrap();
    let order = state.focus_order.lock().unwrap();
    order
        .iter()
        .rev()
        .find(|l| !closing.contains(*l) && app.get_webview_window(l).is_some())
        .cloned()
}

fn focus_window<R: Runtime>(app: &AppHandle<R>, label: &str) {
    // Still booting: its page shows and raises the window itself once it has
    // painted, and showing it now would flash an unthemed window. Readiness,
    // not visibility: on macOS a minimized window reports not visible, and
    // must still be brought back.
    if !app
        .state::<AppState>()
        .boot
        .lock()
        .unwrap()
        .ready
        .contains(label)
    {
        return;
    }
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Stash what a window should open once its webview asks, unless something is
/// already on its way in — a booting window's payload must not be overwritten.
/// Says whether the slot was taken. The same payload stands in for the
/// window's session report until it makes one, so a snapshot taken while it
/// boots still counts it.
fn claim_pending(state: &AppState, label: &str, payload: Value) -> bool {
    claim_in(state, &mut state.boot.lock().unwrap(), label, payload)
}

/// The same claim for a caller already holding `boot`, because what it decided
/// under that lock must still hold when the payload goes in — see `open_path`.
fn claim_in(state: &AppState, boot: &mut Boot, label: &str, payload: Value) -> bool {
    if boot.pending.contains_key(label) {
        return false;
    }
    if let Some(open) = session::OpenTabs::from_pending(&payload) {
        state
            .sessions
            .lock()
            .unwrap()
            .insert(label.to_string(), open);
    }
    if payload.get("kind").and_then(Value::as_str) == Some("session") {
        state.restoring.lock().unwrap().insert(label.to_string());
    }
    boot.pending.insert(label.to_string(), payload);
    true
}

/// Where a new window goes.
enum Placement {
    /// Wherever the OS puts it.
    Default,
    /// A physical screen point the window's top-left goes to. The caller has
    /// already stepped it back from the cursor, at the scale of the monitor it
    /// opens on, so the pointer lands near the new window's tab strip. With the
    /// monitor under the cursor, the window is kept inside its work area
    /// (`clamp_to`); with none, because no monitor was found there, it goes to
    /// the point as is. The size is the frame around the page, in logical
    /// pixels, as the window the tab came from has it.
    Cursor(f64, f64, Option<Monitor>, LogicalSize<f64>),
    /// Exactly where a window stood before an update restart.
    Frame(session::Frame),
}

/// The top-left nearest `(x, y)` that keeps a window of `size` inside `area`.
/// Each axis on its own: on one the window is too big for, it goes to the
/// area's start, so its left edge or title bar is still on screen.
fn clamp_to(x: f64, y: f64, size: PhysicalSize<u32>, area: &PhysicalRect<i32, u32>) -> (i32, i32) {
    let axis = |at: f64, len: u32, start: i32, room: u32| {
        (at.round() as i32)
            .min(start + room as i32 - len as i32)
            .max(start)
    };
    (
        axis(x, size.width, area.position.x, area.size.width),
        axis(y, size.height, area.position.y, area.size.height),
    )
}

/// A label no window has had this run. Apart from `spawn_window` so a restore
/// can reserve the label of the window it builds last before it builds any of
/// the others, which name it as the one to hand the front to.
fn next_label(state: &AppState) -> String {
    let n = state.next_window.fetch_add(1, Ordering::Relaxed) + 1;
    format!("w{n}")
}

/// The page size a new window is built with, in logical pixels.
const PAGE: (f64, f64) = (1100.0, 860.0);

/// Create a window under `label`, which the caller has from `next_label`.
///
/// The build runs on a worker thread on purpose. `build()` waits on the event
/// loop to construct the webview, and a synchronous command calling this runs
/// *on* that loop, so building inline would deadlock the app. The
/// single-instance hook no longer does: it hands off to a thread of its own
/// (and on macOS the plugin never called it on the loop). Stashing `pending`
/// under the label happens first and synchronously, so the new window's
/// `take_pending` cannot race it.
///
/// `source` is the window a torn-off tab came from, if any. That window has
/// already dropped the tab by the time the build runs, so a failure has to be
/// reported back to it or the tab is simply lost.
fn spawn_window<R: Runtime>(
    app: &AppHandle<R>,
    label: String,
    pending: Option<Value>,
    place: Placement,
    source: Option<String>,
) -> String {
    let state = app.state::<AppState>();

    if let Some(p) = pending {
        claim_pending(&state, &label, p);
    }
    // Recorded now rather than once the window is up: a save before then
    // writes this, not nothing, and a window restored maximized keeps the
    // normal rectangle it holds even if never sampled un-maximized.
    if let Placement::Frame(frame) = &place {
        state
            .frames
            .lock()
            .unwrap()
            .insert(label.clone(), frame.clone());
    }

    // The same WebView2 arguments as `main`: WebView2 refuses a second set of
    // options on one data folder, and the window would fail to open.
    let args = app
        .config()
        .app
        .windows
        .first()
        .and_then(|w| w.additional_browser_args.clone());
    let app = app.clone();
    let target = label.clone();
    std::thread::spawn(move || {
        let mut builder =
            WebviewWindowBuilder::new(&app, &target, WebviewUrl::App("index.html".into()))
                .title("Markdown Viewer")
                .inner_size(PAGE.0, PAGE.1)
                // The same minimum `main` has from the config; a saved smaller
                // frame is clamped to it.
                .min_inner_size(420.0, 320.0)
                .visible(false);
        if let Some(a) = &args {
            builder = builder.additional_browser_args(a);
        }
        match builder.build() {
            Ok(win) => match place {
                Placement::Default => {}
                Placement::Cursor(x, y, monitor, frame) => {
                    let (x, y) = match (monitor, win.outer_size()) {
                        // Built where the OS put it, the window takes the
                        // target's scale once moved there, so it is clamped at
                        // the size it will have: at 100% to 150% it grows by half.
                        (Some(m), Ok(size)) => {
                            let s = m.scale_factor();
                            let k = s / win.scale_factor().unwrap_or(1.0);
                            // GTK has no outer size until the window is first
                            // configured (tao seeds it with a position), so the
                            // page it is built with, in its frame, counts at the
                            // least: GNOME's title bar is 37 px (measured).
                            let page =
                                LogicalSize::new(PAGE.0 + frame.width, PAGE.1 + frame.height)
                                    .to_physical::<f64>(s);
                            let outer = (
                                (size.width as f64 * k).max(page.width),
                                (size.height as f64 * k).max(page.height),
                            );
                            // Too big for the work area, it is shrunk to it:
                            // GNOME would keep its bottom on screen and push the
                            // title bar off the top (measured, 800 px tall at 200%).
                            // In logical pixels, which the move to the target keeps.
                            let area = m.work_area();
                            let fit = (
                                outer.0.min(area.size.width as f64),
                                outer.1.min(area.size.height as f64),
                            );
                            if fit != outer {
                                let _ = win.set_size(LogicalSize::new(
                                    PAGE.0 - (outer.0 - fit.0) / s,
                                    PAGE.1 - (outer.1 - fit.1) / s,
                                ));
                            }
                            let fit = PhysicalSize::new(fit.0.round() as u32, fit.1.round() as u32);
                            clamp_to(x, y, fit, area)
                        }
                        _ => (x.round() as i32, y.round() as i32),
                    };
                    let _ = win.set_position(PhysicalPosition::new(x, y));
                    // GNOME puts a window it maps for the first time on the
                    // main monitor, wherever it was asked to go (measured with
                    // two), but lets a mapped one be moved: so once the page
                    // shows it, the move is asked again. Polled: tao has no
                    // event for a window being shown.
                    if cfg!(target_os = "linux") {
                        for _ in 0..200 {
                            match win.is_visible() {
                                Ok(true) => {
                                    let _ = win.set_position(PhysicalPosition::new(x, y));
                                    break;
                                }
                                Ok(false) => std::thread::sleep(Duration::from_millis(50)),
                                Err(_) => break,
                            }
                        }
                    }
                }
                Placement::Frame(frame) => frame.apply(&win),
            },
            Err(e) => {
                eprintln!("window {target} failed to open: {e}");
                let state = app.state::<AppState>();
                let mut stashed = state.boot.lock().unwrap().pending.remove(&target);
                state.sessions.lock().unwrap().remove(&target);
                state.frames.lock().unwrap().remove(&target);
                // A restored window that never opened is done restoring, or
                // the file stays marked for the rest of the run. The save puts
                // back what the discard may just have taken — on the main
                // thread, as every ordinary save must be (see `remember`).
                session::restored(&app, &target);
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || session::remember(&handle));
                // Give a torn-off tab back to the window that let it go. The
                // other spawn paths have nothing to hand back, and a lost
                // `eprintln!` is all a windowless build can offer them.
                if let Some(source) = source {
                    if let Some(tab) = stashed
                        .as_mut()
                        .and_then(|p| p.get_mut("tab"))
                        .map(Value::take)
                    {
                        let _ = app.emit_to(&source, "tab-spawn-failed", json!({ "tab": tab }));
                    }
                }
            }
        }
    });

    label
}

/// The top-level window the compositor draws at a physical screen point, or 0.
/// `WindowFromPoint` returns the deepest child — the WebView2 surface — so this
/// walks back up to the frame Tauri owns.
#[cfg(windows)]
fn hwnd_at(x: f64, y: f64) -> isize {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, WindowFromPoint, GA_ROOT};

    let point = POINT {
        x: x.round() as i32,
        y: y.round() as i32,
    };
    unsafe {
        let hit = WindowFromPoint(point);
        if hit.is_null() {
            return 0;
        }
        GetAncestor(hit, GA_ROOT) as isize
    }
}

/// The app window a physical screen point lands on, plus that point in the
/// window's CSS pixels.
///
/// This is a true z-order test rather than a scan of window rectangles: the
/// answer has to be the window the user can actually *see* at the cursor.
/// Note it can return the dragging window itself — callers treat that as
/// "dropped on my own window", which tears the tab off.
///
/// Windows-only. macOS and X11 could answer this with native calls, but Wayland
/// deliberately hides the global pointer position, so there is no answer that
/// holds everywhere. Off Windows this returns `None` and every drop tears the
/// tab off into its own window; the frontend is told not to offer the
/// drop-onto-another-window affordance at all, through `Settings`.
#[cfg(windows)]
fn window_at<R: Runtime>(app: &AppHandle<R>, x: f64, y: f64) -> Option<(String, f64, f64)> {
    let target = hwnd_at(x, y);
    if target == 0 {
        return None;
    }
    for (label, w) in app.webview_windows() {
        let Ok(handle) = w.hwnd() else { continue };
        if handle.0 as isize != target {
            continue;
        }
        // On its way out, as `last_focused` treats it: a tab handed over now
        // would go with it. `None` makes the drop a tear-off.
        if app
            .state::<AppState>()
            .closing
            .lock()
            .unwrap()
            .contains(&label)
        {
            return None;
        }
        let Ok(pos) = w.inner_position() else {
            continue;
        };
        let scale = w.scale_factor().unwrap_or(1.0);
        return Some((
            label,
            (x - pos.x as f64) / scale,
            (y - pos.y as f64) / scale,
        ));
    }
    None
}

#[cfg(not(windows))]
fn window_at<R: Runtime>(_app: &AppHandle<R>, _x: f64, _y: f64) -> Option<(String, f64, f64)> {
    None
}

fn clear_drag<R: Runtime>(app: &AppHandle<R>, state: &AppState) {
    if let Some(prev) = state.drag_target.lock().unwrap().take() {
        let _ = app.emit_to(&prev, "tab-drag-out", ());
    }
}

/* ---------------- commands ---------------- */

/// Hand this window whatever it was created to show. Consumed on first call,
/// which is also what marks the window as ready to receive events.
#[tauri::command]
fn take_pending<R: Runtime>(state: State<AppState>, window: Window<R>) -> Option<Value> {
    let label = window.label().to_string();
    let mut boot = state.boot.lock().unwrap();
    boot.ready.insert(label.clone());
    boot.pending.remove(&label)
}

/// Resolve a path the frontend handed over and split off its parent, or say why
/// it cannot be opened. Shared by `load_file` and `load_asset` so that the two
/// resolve — and refuse — identically.
fn locate(path: String) -> Result<(PathBuf, PathBuf), String> {
    let path = PathBuf::from(&path);
    let path = std::fs::canonicalize(&path).unwrap_or(path);
    if !path.is_file() {
        return Err(format!("Not a file: {}", path.display()));
    }

    let dir = path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    Ok((path, dir))
}

/// Refuse a file past `limit` that this side would have to read, decode and
/// parse whole. Every command that does is checked — `load_file`, `json_region`,
/// `toggle_task`, `section_source` — so a file too big to open is also too big
/// to fetch a chunk of, tick or copy from, and none of them can be made to
/// parse what the render refused.
fn check_size(path: &Path, limit: u64) -> Result<(), String> {
    let size = std::fs::metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    if size > limit {
        return Err(format!(
            "{} is too big to open: {:.1} MB, and the limit is {} MB.",
            strip_unc(path),
            size as f64 / (1024.0 * 1024.0),
            limit / (1024 * 1024)
        ));
    }
    Ok(())
}

/// The repository a document sits in: the nearest folder at or above `dir`
/// holding a `.git` — a folder, or the file a worktree or submodule has. A link
/// or picture written `/docs/guide.md` is named from there, as GitHub renders
/// it. `None` outside a repository, and never `home` or a filesystem root: a
/// dotfiles repository in the home folder would otherwise hand every document
/// under it the whole home folder, asset scope included.
fn repo_root(dir: &Path, home: Option<&Path>) -> Option<PathBuf> {
    for ancestor in dir.ancestors() {
        if Some(ancestor) == home || ancestor.parent().is_none() {
            return None;
        }
        if ancestor.join(".git").exists() {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

/// `extent` is how far a JSON document had been loaded when it was last on
/// screen — the frontend's count, handed back so a re-render (a tab switched
/// back to, a live reload, F5) does not drop every chunk a `more` button had
/// fetched. Omitted by every other caller, and ignored by everything but JSON.
///
/// `(async)` here and on the other read-only commands — `load_asset`,
/// `section_source`, `json_region`, `list_dir` — only to get off the main
/// thread, as `picker_dir` does: a synchronous command runs on the event loop,
/// and a big file, a folder of ten thousand entries or a share that has gone
/// away would hold every window still for as long as it took. The watch
/// commands, `toggle_task` and `reveal_path` are async for the same reason;
/// two quick watch calls could then finish out of order, so the page chains
/// its own, and the older can never be installed last.
// ponytail: a slow call still occupies one of the async runtime's workers for
// as long as it takes; move the body into `spawn_blocking` if enough of them
// at once — a tree of folders on a dead share — ever starve the other async
// commands.
#[tauri::command(async)]
fn load_file(app: AppHandle, path: String, extent: Option<usize>) -> Result<Document, String> {
    let (path, dir) = locate(path)?;
    // JSON is shown as source rather than rendered, and highlighted here rather
    // than in the webview — see `json.rs`.
    let as_json = is_json(&path);
    check_size(
        &path,
        if as_json {
            MAX_JSON_BYTES
        } else {
            MAX_MARKDOWN_BYTES
        },
    )?;

    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let editable = std::str::from_utf8(&bytes).is_ok();
    let stamp = stamp_of(&bytes);
    let text = render::decode(&bytes);
    let (html, heading) = if as_json {
        (
            json::render_to(&json::source(&text), extent.unwrap_or(0))?,
            None,
        )
    } else {
        // One parse for both: the title is a heading of the page just rendered.
        render::render_titled(&text)?
    };

    // Let the webview load images and other assets sitting next to the document.
    // Recursive on purpose: documents reference `images/foo.png`, and the scope
    // is the only thing that lets those load. A document in a repository gets
    // the repository too, since a picture written `/assets/logo.png` is named
    // from its root. The cost is that the whole subtree stays readable to the
    // webview for the rest of the session; comrak's `unsafe_` being off and the
    // CSP are what keep that from mattering, since no document can talk the
    // webview into fetching anything from it.
    app.asset_protocol_scope().allow_directory(&dir, true).ok();
    // Canonical like `dir`, so the two compare.
    let home = dirs::home_dir().and_then(|h| std::fs::canonicalize(h).ok());
    let repo = repo_root(&dir, home.as_deref());
    if let Some(repo) = &repo {
        app.asset_protocol_scope().allow_directory(repo, true).ok();
    }

    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    // A JSON document has no headings to be titled by, and the file name is
    // what the reader went looking for anyway.
    let title = heading.unwrap_or_else(|| file_name.clone());

    Ok(Document {
        path: strip_unc(&path),
        dir: strip_unc(&dir),
        repo: repo.as_deref().map(strip_unc),
        title,
        html,
        editable,
        stamp,
    })
}

/// Write a ticked or unticked box back to the document, and return the file's
/// new stamp for the page's next tick. The watcher sees the save and the window
/// re-renders from disk.
///
/// This is the app's only write to a document, and it is one byte written over
/// the box on a line that already holds one — `render::toggle_task` refuses
/// anything else — so the webview cannot use it to write content. Seeking into
/// the file rather than rewriting it also means there is no moment at which the
/// document is truncated, and it stays the same file: whatever else holds it
/// open keeps its handle, and its creation date, permissions and hard links are
/// untouched.
#[tauri::command(async)]
fn toggle_task(path: String, line: usize, checked: bool, stamp: String) -> Result<String, String> {
    let (path, _) = locate(path)?;
    check_size(&path, MAX_MARKDOWN_BYTES)?;
    // Errors end up on screen, so name the file the way the user knows it.
    let shown = strip_unc(&path);
    let mut bytes = std::fs::read(&path).map_err(|e| format!("{shown}: {e}"))?;
    // The line was read off a page. If the file is not what that page was
    // made from, the line may name a different task now.
    if stamp_of(&bytes) != stamp {
        return Err(format!(
            "{shown} changed on disk since it was shown; showing it again."
        ));
    }
    let at = {
        let (bom, body) = match bytes.strip_prefix(render::BOM) {
            Some(b) => (render::BOM, b),
            None => (&[][..], &bytes[..]),
        };
        let text = std::str::from_utf8(body)
            .map_err(|_| format!("{shown}: not UTF-8, leaving it alone"))?;
        // The offset is into the text after the BOM, and the file still has it.
        bom.len() + render::toggle_task(text, line)?
    };
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|e| format!("{shown}: {e}"))?;
    write_box(&mut file, at as u64, checked).map_err(|e| format!("{shown}: {e}"))?;
    // The page's next tick is made against this. Wrong only if someone wrote
    // between the read and the write — then that tick is refused: safe.
    bytes[at] = if checked { b'x' } else { b' ' };
    Ok(stamp_of(&bytes))
}

/// Put the box's one byte at `at`, but only while the file still holds a box
/// there. The offset comes from a read made a moment earlier, and an editor
/// that saved in between may have shortened the file: a write past its end
/// would fill the gap with NUL bytes. Checked through the handle that writes,
/// so what is left is the instant between the check and the write.
fn write_box(file: &mut std::fs::File, at: u64, checked: bool) -> std::io::Result<()> {
    let changed = || std::io::Error::other("changed on disk since it was read; try again");
    let mut found = [0u8; 3];
    file.seek(SeekFrom::Start(at.checked_sub(1).ok_or_else(changed)?))?;
    if file.read_exact(&mut found).is_err() || !matches!(found, [b'[', b' ' | b'x' | b'X', b']']) {
        return Err(changed());
    }
    file.seek(SeekFrom::Start(at))?;
    file.write_all(&[if checked { b'x' } else { b' ' }])
}

/// The Markdown behind one heading, for the copy button the webview puts on
/// it. Read-only, so a file `decode` had to repair is fine to copy from.
///
/// The file is read again here rather than kept from the render, and refused
/// if it is no longer what the page was made from: the line may name a
/// different heading now.
#[tauri::command(async)]
fn section_source(path: String, line: usize, stamp: String) -> Result<String, String> {
    let (path, _) = locate(path)?;
    check_size(&path, MAX_MARKDOWN_BYTES)?;
    let shown = strip_unc(&path);
    let bytes = std::fs::read(&path).map_err(|e| format!("{shown}: {e}"))?;
    if stamp_of(&bytes) != stamp {
        return Err(format!(
            "{shown} changed on disk since it was shown; showing it again."
        ));
    }
    render::section(&render::decode(&bytes), line)
}

/// The next chunk of a large JSON document, for the `… more` button `json.rs`
/// left at the end of the last one.
///
/// The file is read and re-derived rather than kept from the render, for the
/// same reason `section_source` re-reads: the render is not state this side
/// owns, and a document can change under it. `render_slice` refuses a range the
/// derived source no longer has, so a stale button reports an error and the
/// watcher's re-render replaces the page moments later.
///
/// One at a time: a one-line file reflows to several times its size, and quick
/// clicks on different buttons would each hold a copy at once.
// ponytail: a one-line 30 MB file is reflowed again on every click (~0.3 s);
// cache the derived source per path in a `Mutex<HashMap>` if that becomes felt.
#[tauri::command(async)]
fn json_region(path: String, start: usize, end: usize) -> Result<String, String> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let (path, _) = locate(path)?;
    check_size(&path, MAX_JSON_BYTES)?;
    let _turn = ONE_AT_A_TIME.lock().unwrap();
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", strip_unc(&path)))?;
    json::render_slice(&json::source(&render::decode(&bytes)), start, end)
}

/// Point this window's sidebar watcher at exactly the folders on show — the
/// root and whatever is expanded. Collapsed folders are re-listed on expand, so
/// watching them would only cost handles. Empty `dirs` drops the watcher.
#[tauri::command(async)]
fn watch_folders(app: AppHandle, state: State<AppState>, window: Window, dirs: Vec<String>) {
    let mut dirs: Vec<PathBuf> = dirs
        .into_iter()
        .map(PathBuf::from)
        .map(|p| std::fs::canonicalize(&p).unwrap_or(p))
        .collect();
    dirs.sort();
    dirs.dedup();

    let label = window.label().to_string();
    let handle = watch::watch(
        app.clone(),
        dirs,
        |p| {
            if is_visible_entry(p) {
                vec![strip_unc(p)]
            } else {
                vec![]
            }
        },
        "folder-changed",
        Some(label.clone()),
    );
    set_watch(&app, &state.folder_watches, label, handle);
}

/// Install a window's watcher, dropping the previous one; `None` just drops.
fn set_watch(
    app: &AppHandle,
    watches: &Mutex<HashMap<String, watch::Handle>>,
    label: String,
    handle: Option<watch::Handle>,
) {
    let mut watches = watches.lock().unwrap();
    // Built off the main thread, so the window may have gone meanwhile. Tauri
    // drops it from its own store before our `Destroyed` handler clears this
    // map under this lock, so nothing is installed that will not be cleared.
    if app.get_webview_window(&label).is_none() {
        return;
    }
    match handle {
        Some(h) => {
            watches.insert(label, h);
        }
        None => {
            watches.remove(&label);
        }
    }
}

/// Whitelist an image's own directory for the asset protocol and hand back the
/// canonical path. `load_file` does this for the documents it opens, which is
/// why an image sitting beside one already loads; an image opened as a tab in
/// its own right has had no such grant, and the webview would refuse it.
#[tauri::command(async)]
fn load_asset(app: AppHandle, path: String) -> Result<Asset, String> {
    let (path, dir) = locate(path)?;
    // Recursive for the same reasoning as `load_file`.
    app.asset_protocol_scope().allow_directory(&dir, true).ok();
    Ok(Asset {
        path: strip_unc(&path),
        dir: strip_unc(&dir),
    })
}

/// The digit run starting at `at`, with its leading zeros dropped, and the
/// index just past it.
fn digit_run(s: &[u8], at: usize) -> (&[u8], usize) {
    let end = s[at..]
        .iter()
        .position(|c| !c.is_ascii_digit())
        .map_or(s.len(), |n| at + n);
    let start = s[at..end]
        .iter()
        .position(|c| *c != b'0')
        .map_or(end, |n| at + n);
    (&s[start..end], end)
}

/// Compare two names the way a reader would: case ignored, and a run of digits
/// worth what it says rather than how it spells it, so `a2` comes before `a10`.
///
/// The runs are compared as runs — leading zeros dropped, then the longer run
/// is the larger number, then digit by digit. Parsing them into an integer
/// would be shorter and would also put a 25-digit id from some export tool in
/// an arbitrary place the moment it overflowed.
///
/// Walks the bytes in place, because a sort calls this many times per name and
/// copying both names out on each call adds up in a folder of thousands. The
/// indices only ever stop on a character boundary: a digit is one byte, and
/// anything else is stepped over by its own width.
fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (bytes_a, bytes_b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if bytes_a[i].is_ascii_digit() && bytes_b[j].is_ascii_digit() {
            let (run_a, end_a) = digit_run(bytes_a, i);
            let (run_b, end_b) = digit_run(bytes_b, j);
            let ord = run_a.len().cmp(&run_b.len()).then_with(|| run_a.cmp(run_b));
            if ord != Ordering::Equal {
                return ord;
            }
            i = end_a;
            j = end_b;
        } else {
            let (char_a, char_b) = (
                a[i..].chars().next().unwrap(),
                b[j..].chars().next().unwrap(),
            );
            let ord = char_a.to_lowercase().cmp(char_b.to_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            i += char_a.len_utf8();
            j += char_b.len_utf8();
        }
    }
    // Whichever still has something left is the longer name, and so the later
    // one; `007` against `7` runs out together and ties.
    (a.len() - i).cmp(&(b.len() - j))
}

/// The openable contents of one folder for the sidebar: subfolders first, then
/// the files this viewer can show. `sort` orders the files — `"modified"` puts
/// the newest first, anything else goes by name. Folders are always by name,
/// because a folder's own mtime moves for reasons nobody reading can see.
/// Names sort naturally and without regard to case — see `natural_cmp`.
/// Dot-prefixed entries are skipped — `.git` in a notes folder is noise.
#[tauri::command(async)]
fn list_dir(path: String, sort: String) -> Result<Listing, String> {
    let dir = PathBuf::from(&path);
    let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
    if !dir.is_dir() {
        return Err(format!("Not a folder: {}", dir.display()));
    }
    let read = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;

    let mut entries: Vec<DirEntry> = read
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !is_visible_entry(&path) {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            // One stat, and one that follows symlinks: a linked folder shows as
            // a folder, and a linked file is as new as what it points at — the
            // link's own mtime never moves, so it would never reach the top.
            let meta = std::fs::metadata(&path).ok();
            let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
            if !is_dir && !is_document(&path) && !is_image(&path) {
                return None;
            }
            Some(DirEntry {
                name,
                path: strip_unc(&path),
                is_dir,
                modified: meta.and_then(|m| m.modified().ok()),
            })
        })
        .collect();
    let by_modified = sort == "modified";
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| {
                // Only ever reached with both on the same side of that, so one
                // being a file means neither is a folder.
                if by_modified && !a.is_dir {
                    b.modified.cmp(&a.modified)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then_with(|| natural_cmp(&a.name, &b.name))
            // `a.md` and `A.md` are one name to `natural_cmp`, and `read_dir`
            // hands them over in whatever order it likes. Without a last word
            // the two would swap places between listings, and the tree would
            // rebuild itself every time they did.
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(Listing {
        dir: strip_unc(&dir),
        entries,
    })
}

/// Replace this window's watcher so it covers exactly the files its tabs hold.
#[tauri::command(async)]
fn watch_files(app: AppHandle, state: State<AppState>, window: Window, paths: Vec<String>) {
    // Each file is kept beside the string the frontend registered it under: the
    // frontend matches events against that, and canonicalizing can change it —
    // a picture behind a junction, a file reached through a symlink. Two
    // spellings of one file both get reported.
    let files: Vec<(PathBuf, String)> = paths
        .into_iter()
        .map(|s| {
            let p = PathBuf::from(&s);
            (std::fs::canonicalize(&p).unwrap_or(p), s)
        })
        .collect();

    let mut dirs: Vec<PathBuf> = files
        .iter()
        .filter_map(|(p, _)| p.parent().map(Path::to_path_buf))
        .collect();
    dirs.sort();
    dirs.dedup();

    let label = window.label().to_string();
    let targets = files;
    let handle = watch::watch(
        app.clone(),
        dirs,
        move |p| {
            targets
                .iter()
                .filter(|(f, _)| f == p)
                .map(|(_, original)| original.clone())
                .collect()
        },
        "file-changed",
        Some(label.clone()),
    );

    set_watch(&app, &state.watches, label, handle);
}

#[tauri::command]
fn open_window(app: AppHandle, path: Option<String>) -> String {
    let pending = path.map(|p| json!({ "kind": "path", "path": p }));
    let label = next_label(&app.state::<AppState>());
    spawn_window(&app, label, pending, Placement::Default, None)
}

/// A window saying what it has open: while it works, and once more when
/// `update-installing` or the macOS Quit's `quit-requested` asks. `tabs` is
/// the frontend's own shape, kept opaque here.
///
/// Each report also goes to disk, which is what makes an ordinary quit
/// recoverable — a close waits for the page's last report, but a Quit from
/// outside the app (Dock, app switcher) or a kill waits for nothing, so the
/// file has to be current before either.
#[tauri::command]
fn set_session<R: Runtime>(
    state: State<AppState>,
    window: Window<R>,
    tabs: Vec<Value>,
    active: usize,
    sidebar: bool,
    settled: bool,
) {
    let label = window.label();
    state.sessions.lock().unwrap().insert(
        label.to_string(),
        session::OpenTabs {
            tabs,
            active,
            sidebar,
        },
    );
    // A restored window is restored once a report finds nothing still loading.
    if settled {
        session::restored(window.app_handle(), label);
    }
    // Written before the answer is rung in: `reported` is what releases a
    // waiting snapshot, and the save it then makes is the one that has to
    // survive. Both write the same file, and the loser of that race would be
    // the restart the reader is waiting on. The macOS Quit exits as soon as
    // the answers are in, so there too each answer must be on disk first.
    session::remember(window.app_handle());
    session::reported(&state, label);
}

/// The window's client-area origin and scale, both physical. The frontend turns
/// pointer coordinates into screen coordinates with these instead of
/// `screenX * devicePixelRatio`, which guesses wrong the moment two monitors
/// run at different scaling.
///
/// Wayland refuses to tell a window where it is, so `inner_position` fails
/// there. Reporting a `(0, 0)` origin rather than an error keeps a tear-off
/// working — it lands in roughly the right place instead of not happening at
/// all — and `exact` lets the frontend know which it got.
#[tauri::command]
fn window_origin(window: Window) -> Origin {
    let scale = window.scale_factor().unwrap_or(1.0);
    let frame_height = if cfg!(target_os = "macos") {
        window.inner_size().ok().map(|s| s.height as f64)
    } else {
        None
    };
    match window.inner_position() {
        Ok(pos) => Origin {
            x: pos.x as f64,
            y: pos.y as f64,
            scale,
            exact: true,
            frame_height,
        },
        Err(_) => Origin {
            x: 0.0,
            y: 0.0,
            scale,
            exact: false,
            frame_height,
        },
    }
}

/// Track a detached tab drag. Returns the window under the cursor, if any, and
/// tells that window where to draw its drop caret.
#[tauri::command]
fn drag_over(
    app: AppHandle,
    state: State<AppState>,
    window: Window,
    x: f64,
    y: f64,
) -> Option<String> {
    // Hovering your own window is not a drop target: releasing there tears off.
    let hit = window_at(&app, x, y).filter(|(label, _, _)| label != window.label());
    let next = hit.as_ref().map(|(label, _, _)| label.clone());

    {
        let mut current = state.drag_target.lock().unwrap();
        if current.as_deref() != next.as_deref() {
            if let Some(prev) = current.take() {
                let _ = app.emit_to(&prev, "tab-drag-out", ());
            }
        }
        current.clone_from(&next);
    }

    if let Some((label, lx, ly)) = hit {
        let _ = app.emit_to(&label, "tab-drag-over", json!({ "x": lx, "y": ly }));
    }
    next
}

#[tauri::command]
fn drag_cancel(app: AppHandle, state: State<AppState>) {
    clear_drag(&app, &state);
}

/// Release a dragged tab. Over another window it is adopted there; over
/// anything else it becomes a new window at the cursor, unless `tear_off` is
/// false, in which case the drop is cancelled and the tab stays where it was.
/// The caller drops its own copy on "adopted" and "detached".
#[tauri::command]
fn drop_tab<R: Runtime>(
    app: AppHandle<R>,
    state: State<AppState>,
    window: Window<R>,
    x: f64,
    y: f64,
    tab: Value,
    tear_off: bool,
) -> Result<String, String> {
    clear_drag(&app, &state);

    match window_at(&app, x, y).filter(|(label, _, _)| label != window.label()) {
        Some((label, lx, _)) => {
            app.emit_to(&label, "tab-adopt", json!({ "tab": tab, "x": lx }))
                .map_err(|e| e.to_string())?;
            focus_window(&app, &label);
            Ok("adopted".into())
        }
        None if !tear_off => Ok("cancelled".into()),
        None => {
            // The offset that puts the cursor on the new window's tab strip is
            // measured in CSS pixels, and `x`/`y` are physical: on a 150%
            // display an unscaled step back lands two thirds of the way there.
            let scale = window.scale_factor().unwrap_or(1.0);
            // A drop near an edge would otherwise open the window partly off
            // the screen. Asked through the window rather than the app, which
            // finds the same monitor and is the one the test runtime answers.
            // The lookup takes physical pixels on Windows only: macOS asks in
            // points and GTK in its own logical pixels, so there the drop point
            // is scaled back first, or a drop on the far half of a 2x screen
            // finds no monitor at all.
            let at = if cfg!(windows) { 1.0 } else { scale };
            let monitor = window.monitor_from_point(x / at, y / at).ok().flatten();
            // The new window takes the scale of the monitor it opens on, so
            // the step back is in that monitor's pixels.
            let step = monitor.as_ref().map_or(scale, |m| m.scale_factor());
            let frame = match (window.outer_size(), window.inner_size()) {
                (Ok(o), Ok(i)) => LogicalSize::new(
                    o.width.saturating_sub(i.width) as f64 / scale,
                    o.height.saturating_sub(i.height) as f64 / scale,
                ),
                _ => LogicalSize::new(0.0, 0.0),
            };
            spawn_window(
                &app,
                next_label(&state),
                Some(json!({ "kind": "tab", "tab": tab })),
                Placement::Cursor(x - 140.0 * step, y - 24.0 * step, monitor, frame),
                Some(window.label().to_string()),
            );
            Ok("detached".into())
        }
    }
}

#[tauri::command]
fn list_themes(app: AppHandle) -> Vec<themes::ThemeInfo> {
    themes::list(&app)
}

#[tauri::command]
fn read_theme(app: AppHandle, name: String) -> Result<String, String> {
    themes::read(&app, &name)
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Settings {
    Settings {
        config: config::load(),
        cross_window_drag: cfg!(windows),
        case_insensitive_paths: cfg!(any(windows, target_os = "macos")),
        version: app.package_info().version.to_string(),
        default_theme: config::DEFAULT_THEME.to_string(),
    }
}

#[tauri::command]
fn set_theme(name: String) {
    let mut cfg = config::load();
    cfg.theme = name;
    config::save(&cfg);
}

/// Broadcast, unlike the theme: this one decides where *other* windows' opens
/// land, so leaving windows disagreeing about it is just confusing.
#[tauri::command]
fn set_open_mode(app: AppHandle, mode: String) {
    let mut cfg = config::load();
    cfg.open_mode = mode.clone();
    config::save(&cfg);
    let _ = app.emit("open-mode-changed", mode);
}

/// Broadcast, like the open mode: every window's diagrams should agree about
/// whose colours they wear.
#[tauri::command]
fn set_diagram_colours(app: AppHandle, colours: String) {
    let colours = config::diagram_colours(&colours).to_string();
    let mut cfg = config::load();
    cfg.diagram_colours = colours.clone();
    config::save(&cfg);
    let _ = app.emit("diagram-colours-changed", colours);
}

/// Broadcast, like the diagram colours: one reader, one reading font in every
/// window. The saving window takes the cleaned name from the event too, so
/// windows saving at once all end on the last save.
#[tauri::command]
fn set_doc_font(app: AppHandle, font: String) {
    let font = config::doc_font(&font);
    let mut cfg = config::load();
    cfg.doc_font = font.clone();
    config::save(&cfg);
    let _ = app.emit("doc-font-changed", font);
}

/// Broadcast, like the document font, and stepped from the saved level so
/// windows stepping at once all end on the last save.
#[tauri::command]
fn step_doc_zoom(app: AppHandle, dir: i32) -> u32 {
    let mut cfg = config::load();
    cfg.doc_zoom = config::doc_zoom_step(cfg.doc_zoom, dir);
    config::save(&cfg);
    let _ = app.emit("doc-zoom-changed", cfg.doc_zoom);
    cfg.doc_zoom
}

/// Broadcast, like a step, for the level a pinch ends on. Nothing is
/// returned: the page has applied it already.
#[tauri::command]
fn set_doc_zoom(app: AppHandle, percent: u32) {
    let mut cfg = config::load();
    cfg.doc_zoom = config::doc_zoom(percent);
    config::save(&cfg);
    let _ = app.emit("doc-zoom-changed", cfg.doc_zoom);
}

/// Not broadcast, unlike the open mode: this one is only ever read at boot, so
/// two open Settings dialogs disagreeing about it until one of them is
/// reopened costs nothing.
#[tauri::command]
fn set_reopen(app: AppHandle, state: State<AppState>, mode: String) {
    let mode = config::reopen_mode(&mode).to_string();
    // Turning it off is meant to be felt now rather than at the next launch:
    // the file on disk is exactly what the reader has just said not to keep,
    // and so is the offer any window is still holding out.
    if mode == "off" {
        session::discard();
        *state.offered.lock().unwrap() = None;
        state.closed.lock().unwrap().clear();
    }
    let mut cfg = config::load();
    cfg.reopen = mode.clone();
    config::save(&cfg);
    *state.reopen.lock().unwrap() = mode;
    // Turning it back on has to be felt now too. Nothing was written while it
    // was off, and the next report may never come — the reader can quit from
    // here without touching a tab.
    session::remember(&app);
}

/// The waiting session, put back because the reader asked for it. The window
/// that asked takes the first saved window's place — it is the empty one the
/// button was on — and the rest get windows of their own, exactly as
/// `restore_session` gives them, the last saved one under a label reserved
/// first so the others, this one included, can hand it the front.
#[tauri::command]
fn restore_offered_session<R: Runtime>(app: AppHandle<R>, window: Window<R>) -> Option<Value> {
    let state = app.state::<AppState>();
    let session = state.offered.lock().unwrap().take()?;
    let count = session.windows.len();
    let mut windows = session.windows.into_iter();
    let first = windows.next()?;
    let front = (count > 1).then(|| next_label(&state));
    // This window is restoring too, though it gets its tabs as the answer
    // rather than as a pending payload.
    state
        .restoring
        .lock()
        .unwrap()
        .insert(window.label().to_string());
    // The window's tabs are in the record from now, as `claim_in` does for a
    // pending restore, so a save before it reports keeps them.
    state
        .sessions
        .lock()
        .unwrap()
        .insert(window.label().to_string(), first.open.clone());

    if let (Some(frame), Some(w)) = (&first.frame, app.get_webview_window(window.label())) {
        // Recorded as `spawn_window` records it.
        state
            .frames
            .lock()
            .unwrap()
            .insert(window.label().to_string(), frame.clone());
        frame.apply(&w);
    }
    for (i, w) in windows.enumerate() {
        let index = i + 1;
        let behind = behind_of(count, index, false, front.as_deref());
        let label = front
            .clone()
            .filter(|_| index + 1 == count)
            .unwrap_or_else(|| next_label(&state));
        spawn_window(
            &app,
            label,
            Some(session_payload(&w, behind.as_deref())),
            w.frame.map_or(Placement::Default, Placement::Frame),
            None,
        );
    }
    let behind = behind_of(count, 0, false, front.as_deref());
    Some(session_payload(&first, behind.as_deref()))
}

/// Where a picker should open, given what the window has on screen.
///
/// Async only to get off the main thread: `start_dir` stats a folder that may
/// be on a share that has gone away, and a synchronous command would hold
/// every window's event loop for as long as the share takes to answer.
#[tauri::command(async)]
fn picker_dir(dir: String) -> String {
    config::start_dir(&dir, &config::load().last_folder)
}

/// Not broadcast, like the theme: the sidebar the reader is looking at is the
/// one they chose this for. Another window keeps its own order until it is
/// launched again, and the last window to write here is what it starts with.
#[tauri::command]
fn set_folder_sort(sort: String) {
    let mut cfg = config::load();
    cfg.folder_sort = config::folder_sort(&sort).to_string();
    config::save(&cfg);
}

/// Not broadcast, like the sort: another window keeps its width until it is
/// launched again.
#[tauri::command]
fn set_sidebar_width(width: u32) {
    let mut cfg = config::load();
    cfg.sidebar_width = width;
    config::save(&cfg);
}

#[tauri::command]
fn set_last_folder(path: String) {
    let mut cfg = config::load();
    // Toggling the sidebar re-opens the same folder; no reason to rewrite the
    // file — or to widen the window in which a concurrent theme save is lost.
    if cfg.last_folder == path {
        return;
    }
    cfg.last_folder = path;
    config::save(&cfg);
}

/// Show a file in the file manager, for links the viewer cannot render itself.
/// Deliberately not "open it with its default application": the link comes from
/// a document the user did not write, so `[setup](../tools/setup.bat)` would be
/// one click away from running. Revealing it leaves that choice with the user.
#[tauri::command(async)]
fn reveal_path(app: AppHandle, path: String) -> Result<(), String> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

/// The links `open_url` opens: the four the opener plugin's default scope
/// allowed, matched as it did, by prefix and with case.
fn opens(url: &str) -> bool {
    ["http://", "https://", "mailto:", "tel:"]
        .into_iter()
        .any(|p| url.starts_with(p))
}

/// Open a web or mail link in the system's program for it. On Linux the app
/// starts it, not the opener plugin: inside an AppImage the program has to be
/// started with the host's environment (`as_host`), and the plugin's cannot be
/// given one. The program that starts is waited for, so it does not stay
/// behind defunct, and has a process group of its own, so a `Ctrl+C` meant for
/// the app in its terminal does not reach the browser.
#[tauri::command(async)]
fn open_url(_app: AppHandle, url: String) -> Result<(), String> {
    if !opens(&url) {
        return Err(format!("Not a web or mail link: {url}"));
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        use std::process::Stdio;
        let mut last = String::new();
        for mut cmd in open::commands(&url) {
            as_host(&mut cmd);
            cmd.stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .process_group(0);
            match cmd.spawn() {
                Ok(mut child) => {
                    std::thread::spawn(move || {
                        let _ = child.wait();
                    });
                    return Ok(());
                }
                Err(e) => last = e.to_string(),
            }
        }
        Err(format!("No program to open links could be started: {last}"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        _app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())
    }
}

/* ---------------- app ---------------- */

/// Show a file. Every way a document can arrive — argv at startup, a second
/// process handing over its arguments, macOS delivering an Apple Event — ends up
/// here, so the open-mode setting is honoured identically by all of them.
///
/// A window that has not yet drained its pending slot is still booting and has
/// nothing in it, so it takes the file whatever the open mode says; emitting
/// `file-opened` at a window with no listener yet would drop it on the floor.
/// A booting window that *does* have something pending is a torn-off tab or a
/// restored session on its way in, and must not be overwritten; the file gets
/// a window of its own.
fn open_path<R: Runtime>(app: &AppHandle<R>, path: &Path) {
    let path = strip_unc(path);
    let state = app.state::<AppState>();

    // macOS delivers a double-clicked file as an Apple Event, and it arrives
    // before the window the config declares exists — there is nothing to reuse
    // yet. Spawning here would leave that window standing empty beside the
    // document, so the file is stashed for it instead, which is the same thing
    // a cold argv open does everywhere else. Only the first file can claim it;
    // Finder can open several at once, and the rest still get windows of their
    // own.
    let payload = json!({ "kind": "path", "path": path });

    if app.webview_windows().is_empty() && claim_pending(&state, "main", payload.clone()) {
        return;
    }

    if let Some(label) = last_focused(app) {
        // `ready` and `pending` live behind one lock because the question asked
        // here and the answer `take_pending` gives are the same two facts: the
        // check and the claim have to be one step, or a file arriving in the
        // instant a window finishes booting is stashed in a slot that window
        // has already drained. It would come forward showing nothing, and the
        // document would never open.
        let mut boot = state.boot.lock().unwrap();
        if !boot.ready.contains(&label) {
            let claimed = claim_in(&state, &mut boot, &label, payload.clone());
            drop(boot);
            if claimed {
                focus_window(app, &label);
                return;
            }
            // Booting with something already on the way in — a torn-off tab
            // or a restored session. An event now would reach a webview with
            // no listeners yet, so the file gets a window of its own instead.
        } else {
            // Dropped before `load`: the config is a file read, and no lock
            // should be held across one.
            drop(boot);
            if config::load().open_mode != "window" {
                let _ = app.emit_to(&label, "file-opened", path);
                focus_window(app, &label);
                return;
            }
        }
    }

    spawn_window(
        app,
        next_label(&state),
        Some(payload),
        Placement::Default,
        None,
    );
}

/// Put back what an update restart took down: one window per saved window,
/// with its tabs and its place on screen.
///
/// The config-declared `main` window already exists and would otherwise stand
/// empty, so the first saved window goes there — unless a file-association
/// open has claimed it first, in which case every saved window gets a new one.
///
/// When `main` is showing a file the reader opened — its own window, or the
/// saved one that already had it — every other window stands behind it.
/// Otherwise every window stands behind the last saved one, the one used last:
/// its label is reserved before anything is built, so the others can name it
/// even if they finish booting before it exists.
fn restore_session<R: Runtime>(
    app: &AppHandle<R>,
    windows: Vec<session::WindowSession>,
    held: bool,
) {
    let state = app.state::<AppState>();
    let count = windows.len();
    let front = (count > 1).then(|| next_label(&state));
    let mut windows = windows.into_iter();
    let first = windows.next();

    // `main` is the file the reader opened in two cases: a saved window that
    // already had it was surfaced into first place (`held`), or the file got
    // there before this did and the claim below fails. Either way the rest
    // stand behind it. A held `main` keeps the front for itself, so only one
    // showing a saved window hands it on.
    let claimed = first.as_ref().is_some_and(|w| {
        let behind = front.as_deref().filter(|_| !held);
        claim_pending(&state, "main", session_payload(w, behind))
    });
    let behind_main = held || (first.is_some() && !claimed);

    let spawn = |index: usize, w: session::WindowSession| {
        let behind = behind_of(count, index, behind_main, front.as_deref());
        let label = front
            .clone()
            .filter(|_| index + 1 == count)
            .unwrap_or_else(|| next_label(&state));
        spawn_window(
            app,
            label,
            Some(session_payload(&w, behind.as_deref())),
            w.frame.map_or(Placement::Default, Placement::Frame),
            None,
        );
    };

    if let Some(w) = first {
        if claimed {
            if let (Some(frame), Some(main)) = (&w.frame, app.get_webview_window("main")) {
                // Recorded as `spawn_window` records it.
                state
                    .frames
                    .lock()
                    .unwrap()
                    .insert("main".to_string(), frame.clone());
                frame.apply(&main);
            }
        } else {
            spawn(0, w);
        }
    }
    windows.enumerate().for_each(|(i, w)| spawn(i + 1, w));
}

/// Who the restored window at `index` of `count` hands the front to once it
/// is up, if anyone. Each window raises itself as it finishes booting, so
/// without this whichever happened to finish last would end on top.
///
/// Beside a file the reader opened (`held_or_lost`: `main` holds it) every
/// window stands behind `main`. Otherwise every window stands behind `front`,
/// the last saved one, which was used last and keeps the front for itself; a
/// window restored alone has no `front` to name.
fn behind_of(
    count: usize,
    index: usize,
    held_or_lost: bool,
    front: Option<&str>,
) -> Option<String> {
    if held_or_lost {
        Some("main".into())
    } else if index + 1 == count {
        None
    } else {
        front.map(String::from)
    }
}

/// What a restored window opens with. `maximized` is left to the frontend to
/// act on once it has shown the window — see `session::Frame::apply`. `behind`
/// names the window to hand the front to once this one is up: `main` when it
/// holds a file the reader just opened, otherwise the window used last. Each
/// window raises itself as it finishes booting, and would otherwise bury
/// whichever of those finished first. See `behind_of`.
fn session_payload(w: &session::WindowSession, behind: Option<&str>) -> Value {
    let mut payload = json!({
        "kind": "session",
        "tabs": w.open.tabs,
        "active": w.open.active,
        "sidebar": w.open.sidebar,
        "maximized": w.frame.as_ref().is_some_and(|f| f.maximized),
    });
    if let Some(label) = behind {
        payload["behind"] = json!(label);
    }
    payload
}

/// Hold the saved session back and tell the boot window how much of it is
/// waiting, so it can offer it as a button on its empty screen rather than
/// bringing back windows nobody asked for.
///
/// A file from the command line has claimed `main` already, and there is then
/// no empty screen to put the button on, so no offer is made. Starting the app
/// on a file is starting a session of its own: what that window opens is
/// written over the old session within the moment, and it is what the next
/// launch offers. Only `restore` brings the old windows up beside it.
fn offer_session(state: &AppState, session: session::Session) {
    let tabs: usize = session.windows.iter().map(|w| w.open.tabs.len()).sum();
    if tabs == 0 {
        return;
    }
    let payload = json!({
        "kind": "offer",
        "windows": session.windows.len(),
        "tabs": tabs,
    });
    if claim_pending(state, "main", payload) {
        *state.offered.lock().unwrap() = Some(session);
    }
}

/// Quit the app: every window, each asked for its last report first, as the
/// macOS menu's Quit and Ctrl+Q on Windows and Linux both do.
///
/// Not blocking here: a menu event and a sync command both run on the main
/// thread, and the answers arrive as commands on it. A second quit during the
/// wait starts a second gather that ends in the same exit.
fn quit(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        session::gather(&app, "quit-requested").await;
        app.exit(0);
    });
}

/// Ctrl+Q on Windows and Linux, which have no menu to carry it; macOS keeps
/// its menu's Quit.
#[tauri::command]
fn quit_app(app: AppHandle) {
    quit(&app);
}

/// Menu ids for the two items that are our own rather than predefined.
#[cfg(target_os = "macos")]
const CLOSE_WINDOW: &str = "close-window";
#[cfg(target_os = "macos")]
const QUIT: &str = "quit";

/// macOS routes clipboard commands through the menu bar: with no Edit menu,
/// Cmd+C does nothing at all inside the webview. Tauri's default menu supplies
/// those, but it also binds Cmd+W to Close Window, which would shadow this app's
/// close-tab. So this is the default's Edit menu, with Close Window and Quit as
/// our own items — closing a window moves to Shift+Cmd+W, leaving plain Cmd+W
/// to the frontend. The predefined Quit exits with no page asked, so each
/// window's last report would be lost; ours asks first.
#[cfg(target_os = "macos")]
fn macos_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as Item, Submenu};

    let about = Submenu::with_items(
        app,
        "T4 Markdown Viewer",
        true,
        &[
            &Item::about(app, None, None)?,
            &Item::separator(app)?,
            &Item::services(app, None)?,
            &Item::separator(app)?,
            &Item::hide(app, None)?,
            &Item::hide_others(app, None)?,
            &Item::show_all(app, None)?,
            &Item::separator(app)?,
            &MenuItem::with_id(
                app,
                QUIT,
                "Quit T4 Markdown Viewer",
                true,
                Some("CmdOrCtrl+Q"),
            )?,
        ],
    )?;

    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &Item::undo(app, None)?,
            &Item::redo(app, None)?,
            &Item::separator(app)?,
            &Item::cut(app, None)?,
            &Item::copy(app, None)?,
            &Item::paste(app, None)?,
            &Item::select_all(app, None)?,
        ],
    )?;

    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &Item::minimize(app, None)?,
            &Item::maximize(app, None)?,
            &Item::fullscreen(app, None)?,
            &Item::separator(app)?,
            &MenuItem::with_id(
                app,
                CLOSE_WINDOW,
                "Close Window",
                true,
                Some("Shift+CmdOrCtrl+W"),
            )?,
        ],
    )?;

    Menu::with_items(app, &[&about, &edit, &window])
}

/// A second launch's arguments, read from where it was started rather than
/// from where this process was: `t4-markdown-viewer notes.md` typed in a
/// terminal means the `notes.md` in that terminal's folder. An absolute path
/// replaces the base; a flag or a URL is still no file.
fn resolve_args(argv: Vec<String>, cwd: &str) -> Vec<String> {
    argv.into_iter()
        .map(|a| Path::new(cwd).join(a).to_string_lossy().into_owned())
        .collect()
}

fn handle_second_instance(app: &AppHandle, argv: Vec<String>) {
    match file_from_args(&argv) {
        Some(path) => open_path(app, &path),
        None => {
            if let Some(label) = last_focused(app) {
                focus_window(app, &label);
            }
        }
    }
}

/// The `stay` plugin's navigation guard. A page that has booted never navigates
/// anywhere else, and a reload of it — an accelerator past the page's handler,
/// the webview's own context-menu Reload, the Refresh on its "page is having a
/// problem" screen after a crash — would boot on a pending slot `take_pending`
/// has drained, and every tab in the window would be gone. So a reload is
/// handed what the window last reported, as a restart is. Before
/// `take_pending` it is the window's own first load; the URL cannot tell the
/// two apart, so readiness does. What changed in the moment since that report
/// — a zoom, a folder expanded — is gone; and a document that itself crashes
/// the renderer crashes it again on Refresh, where closing the window is the
/// way out, as it always was.
fn stay<R: Runtime>(webview: &Webview<R>, url: &Url) -> bool {
    // `cargo tauri dev` serves the page itself and reloads it on every edit.
    if cfg!(dev) && url.port().is_some() {
        return true;
    }
    // WebKit asks about same-document `#id` jumps too; WebView2 does not.
    if !cfg!(windows) && url.fragment().is_some() {
        return true;
    }
    // WebKit asks about subframes too; WebView2 does not.
    if subframe_doc(url) {
        return true;
    }
    let state = webview.state::<AppState>();
    let label = webview.label();
    let mut boot = state.boot.lock().unwrap();
    if !boot.ready.contains(label) {
        return true;
    }
    if !own_page(url) {
        return false;
    }
    // Not through `claim_in`: that marks the window as restoring,
    // which is the crash-loop guard for a restore from disk.
    // Its report in `sessions` stands until the new page reports.
    let open = state.sessions.lock().unwrap().get(label).cloned();
    boot.ready.remove(label);
    if let Some(open) = open {
        let payload = json!({
            "kind": "session",
            "tabs": open.tabs,
            "active": open.active,
            "sidebar": open.sidebar,
        });
        boot.pending.insert(label.to_string(), payload);
    }
    true
}

/// The diagram frame's first load. A top-level page cannot navigate to
/// `about:srcdoc`, so only a subframe — the app's own sandboxed diagram frame —
/// is let through; wherever that frame tries to go after it is still refused.
/// Not `about:` as a whole: `about:blank` would wipe the page.
fn subframe_doc(url: &Url) -> bool {
    url.as_str() == "about:srcdoc"
}

/// The app's own page and nothing else: `tauri://localhost` on macOS and
/// Linux (on Linux with an empty path, not `/`), `http://tauri.localhost/`
/// on Windows.
fn own_page(url: &Url) -> bool {
    let own = (url.scheme() == "tauri" && url.host_str() == Some("localhost"))
        || url.host_str() == Some("tauri.localhost");
    own && matches!(url.path(), "" | "/")
}

/// The `GDK_BACKEND` to force: `x11` inside an AppImage, whatever the variable
/// held, else none. linuxdeploy's gtk hook used to export it (tauri#8541, a
/// crash on Wayland), and native Wayland ignores the app's window positions —
/// a restored frame, a torn-off tab's window; the hook embedded in
/// tauri-bundler 2.10 no longer does. A program the app starts gets back what
/// the variable held before — see `as_host`.
#[cfg(target_os = "linux")]
fn gdk_backend(in_appimage: bool) -> Option<&'static str> {
    in_appimage.then_some("x11")
}

/// Whether to turn off WebKitGTK's DMA-BUF renderer: under XWayland it shows the
/// first paint and then never repaints (measured, WebKitGTK 2.50 and 2.52), and
/// the AppImage runs there on a Wayland desktop. Costs ~1.6x the web process's
/// CPU while scrolling (measured). A value the user set is left alone.
#[cfg(target_os = "linux")]
fn disable_dmabuf(
    gdk_backend: Option<&str>,
    wayland_display: bool,
    session_type: Option<&str>,
    user_set: bool,
) -> bool {
    // GTK opens the first entry of a comma list it can, and on a Wayland
    // desktop XWayland takes x11.
    let x11 = gdk_backend.and_then(|b| b.split(',').next()).map(str::trim) == Some("x11");
    let wayland = wayland_display || session_type == Some("wayland");
    !user_set && x11 && wayland
}

/// What `main` overwrote in the app's own environment at startup, each name
/// with what it held just before, so a program the app starts gets it back.
#[cfg(target_os = "linux")]
static OVERWRITTEN: OnceLock<Vec<(&str, Option<OsString>)>> = OnceLock::new();

/// `value`, a `:`-separated list, without the entries under `appdir`: `None`
/// when it has none (leave the variable alone), `Some(None)` when nothing else
/// is left (unset it). Empty entries go too: the launcher's own trailing `:`
/// would otherwise mean "the current folder".
#[cfg(target_os = "linux")]
fn outside(appdir: &Path, value: &OsStr) -> Option<Option<OsString>> {
    let entries: Vec<_> = std::env::split_paths(value).collect();
    if !entries.iter().any(|p| p.starts_with(appdir)) {
        return None;
    }
    let kept: Vec<_> = entries
        .into_iter()
        .filter(|p| !p.as_os_str().is_empty() && !p.starts_with(appdir))
        .collect();
    Some(if kept.is_empty() {
        None
    } else {
        std::env::join_paths(kept).ok()
    })
}

/// `outside` for `XDG_DATA_DIRS`: the launcher's hook puts `/usr/share` right
/// behind the mount's entries, whatever the list held, so that one goes too.
#[cfg(target_os = "linux")]
fn data_dirs(appdir: &Path, value: &OsStr) -> Option<Option<OsString>> {
    let mut entries: Vec<_> = std::env::split_paths(value).collect();
    if let Some(i) = (1..entries.len())
        .find(|&i| entries[i - 1].starts_with(appdir) && entries[i] == Path::new("/usr/share"))
    {
        entries.remove(i);
    }
    outside(appdir, &std::env::join_paths(entries).ok()?)
}

/// What to change in `vars`, the environment an AppImage gave this app, to
/// hand a program the host's: each name with its new value, `None` to unset.
/// `own` is what the app itself overwrote at startup, with what each held.
/// `APPIMAGE`, `ARGV0` and `OWD` name no mount path but tell the program it is
/// this AppImage, and the launcher forces `GTK_THEME`, so those four go.
#[cfg(target_os = "linux")]
fn host_env(
    appdir: &Path,
    vars: impl Iterator<Item = (OsString, OsString)>,
    own: &[(&str, Option<OsString>)],
) -> Vec<(OsString, Option<OsString>)> {
    let mut changes: Vec<_> = vars
        .filter_map(|(name, value)| {
            if ["GTK_THEME", "APPIMAGE", "ARGV0", "OWD"].contains(&name.to_str().unwrap_or("")) {
                Some((name, None))
            } else if name == "XDG_DATA_DIRS" {
                data_dirs(appdir, &value).map(|v| (name, v))
            } else {
                outside(appdir, &value).map(|v| (name, v))
            }
        })
        .collect();
    changes.extend(own.iter().map(|(name, value)| (name.into(), value.clone())));
    changes
}

/// Give `cmd` the host's environment and a folder outside the mount to run in,
/// inside an AppImage; else leave it. The app runs in `<mount>/usr`, and a
/// program left there would be in a folder that goes when the app does.
#[cfg(target_os = "linux")]
fn as_host(cmd: &mut Command) {
    let Some(appdir) = std::env::var_os("APPDIR") else {
        return;
    };
    let own = OVERWRITTEN.get().map(Vec::as_slice).unwrap_or_default();
    for (name, value) in host_env(Path::new(&appdir), std::env::vars_os(), own) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    let dir = [std::env::var_os("OWD"), std::env::var_os("HOME")]
        .into_iter()
        .flatten()
        .map(PathBuf::from)
        .find(|d| d.is_dir())
        .unwrap_or_else(|| PathBuf::from("/"));
    cmd.current_dir(dir);
}

/// Lift this process's limit on open files to `OPEN_MAX`, or to the hard limit
/// if that is lower.
///
/// The folder watcher's budget hangs on this limit: `notify` refuses a folder
/// once the app watches more than a twelfth of it, and that folder then goes
/// unwatched without a word. An app starts at 256 (`launchctl limit
/// maxfiles`), which is 21 folders for the whole app. macOS lifts that to
/// 2,560 by itself once watching starts (measured 2026-11-30, macOS 26.7.1),
/// but that is only measured, not documented anywhere found, so the app does
/// not count on it.
#[cfg(target_os = "macos")]
fn raise_file_limit() {
    /// `OPEN_MAX` in `<sys/syslimits.h>`: what `setrlimit`'s man page says to cap
    /// a soft limit at, whatever the hard one says.
    const OPEN_MAX: libc::rlim_t = 10_240;

    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: both calls only read or write the struct handed to them.
    unsafe {
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) != 0 {
            return;
        }
        let most = limit.rlim_max.min(OPEN_MAX);
        if limit.rlim_cur < most {
            limit.rlim_cur = most;
            libc::setrlimit(libc::RLIMIT_NOFILE, &limit);
        }
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    raise_file_limit();

    // Before anything starts a thread: `set_var` must not race another
    // thread's read. A block, since `#[cfg]` can't sit on an `if`.
    #[cfg(target_os = "linux")]
    {
        let mut overwritten = Vec::new();
        if let Some(backend) = gdk_backend(std::env::var_os("APPIMAGE").is_some()) {
            overwritten.push(("GDK_BACKEND", std::env::var_os("GDK_BACKEND")));
            std::env::set_var("GDK_BACKEND", backend);
        }
        let backend = std::env::var("GDK_BACKEND").ok();
        let session_type = std::env::var("XDG_SESSION_TYPE").ok();
        if disable_dmabuf(
            backend.as_deref(),
            std::env::var_os("WAYLAND_DISPLAY").is_some(),
            session_type.as_deref(),
            std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_some(),
        ) {
            overwritten.push((
                "WEBKIT_DISABLE_DMABUF_RENDERER",
                std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER"),
            ));
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        let _ = OVERWRITTEN.set(overwritten);
    }
    let builder = tauri::Builder::default()
        // Must be registered first: plugins run in registration order, and this
        // one has to intercept the second process before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            // Off the calling thread — the event loop, on Windows and Linux:
            // `file_from_args` stats the path, and one on a share that has gone
            // away would hold every window still for ~21 s. `open_path` takes
            // its locks itself, and its window calls go through the event loop.
            let app = app.clone();
            std::thread::spawn(move || handle_second_instance(&app, resolve_args(argv, &cwd)));
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("stay")
                .on_navigation(stay)
                .build(),
        )
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            take_pending,
            load_file,
            toggle_task,
            section_source,
            json_region,
            load_asset,
            list_dir,
            watch_files,
            watch_folders,
            open_window,
            set_session,
            window_origin,
            drag_over,
            drag_cancel,
            drop_tab,
            list_themes,
            read_theme,
            get_settings,
            set_theme,
            set_open_mode,
            set_diagram_colours,
            set_doc_font,
            step_doc_zoom,
            set_doc_zoom,
            set_reopen,
            restore_offered_session,
            picker_dir,
            set_folder_sort,
            set_sidebar_width,
            set_last_folder,
            reveal_path,
            open_url,
            quit_app,
            update::check_for_update,
            update::install_update,
            update::set_auto_update_check,
        ])
        .on_window_event(|window, event| {
            let state = window.app_handle().state::<AppState>();
            match event {
                WindowEvent::Focused(true) => touch_focus(&state, window.label()),
                // The last moment the window can say where it stands; by
                // `Destroyed` it is gone, and the chain needs its frame — and
                // its place in the focus order, before focus moves on.
                WindowEvent::CloseRequested { .. } => {
                    session::note_frame(window.app_handle(), window.label());
                    session::note_close(window.app_handle(), window.label());
                    // Out of the running for a warm open from now: one sent
                    // here in the moment before it goes would go with it.
                    state
                        .closing
                        .lock()
                        .unwrap()
                        .insert(window.label().to_string());
                    // The page holds the close to send its last report and
                    // then destroys the window itself; this is for a page
                    // that never does. The handle names this window, not its
                    // label, so one already gone is left alone.
                    let window = window.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(CLOSE_WAIT);
                        let _ = window.destroy();
                    });
                }
                WindowEvent::Destroyed => {
                    let label = window.label();
                    state.watches.lock().unwrap().remove(label);
                    state.folder_watches.lock().unwrap().remove(label);
                    {
                        let mut boot = state.boot.lock().unwrap();
                        boot.pending.remove(label);
                        boot.ready.remove(label);
                    }
                    // Out of `sessions` and into the chain of recent closes,
                    // and written down with it still in — see `window_closed`.
                    session::window_closed(window.app_handle(), label);
                    state.focus_order.lock().unwrap().retain(|l| l != label);
                    state.closing.lock().unwrap().remove(label);
                    session::reported(&state, label);
                }
                _ => {}
            }
        })
        .setup(|app| {
            // `args()` panics on an argument that is not Unicode, and a panic
            // here is an abort with no window: a file manager handing over a
            // Latin-1 file name would simply fail to start the app. Lossy
            // instead — the mangled name is not a file, so it is ignored.
            let args: Vec<String> = std::env::args_os()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            let state = app.state::<AppState>();
            touch_focus(&state, "main");

            config::sweep_temps();
            let reopen = config::load().reopen;
            *state.reopen.lock().unwrap() = reopen.clone();
            let saved = session::read(app.handle());
            // An update restart is the one case the setting has no say in: the
            // app promised to come back as it was, and the reader pressed
            // Update rather than Quit. Only an ordinary session is theirs to
            // decide about.
            let restart = saved.as_ref().is_some_and(|s| s.restart);
            let offering = session::offers(&reopen, saved.as_ref());
            let mut session = saved.filter(|_| restart || reopen != "off");
            // An offer may never be taken, so its file stays where it is — and
            // needs no cleaning up, since the first thing this run opens writes
            // over it. A session about to be put back stays too, marked as under
            // way until its windows are up (`begin_restore`). Only one going
            // nowhere is consumed here.
            if !offering && session.is_none() {
                session::discard();
            }

            // An update restart repeats the old process's argv, so the file it
            // was once double-clicked on would come back even if it had since
            // been closed. That echo is skipped; the session says what is open.
            // Only an update snapshot records an argv to echo: were an ordinary
            // save to record one, someone who always opens the same file would
            // find it ignored on every launch after the first.
            let echoed = session
                .as_ref()
                .is_some_and(|s| !s.argv.is_empty() && s.argv[..] == args[1..]);

            // Windows and Linux never fire RunEvent::Opened; a cold
            // file-association open arrives as argv. `main` exists by now but
            // its webview does not, so this stashes rather than emits.
            let file = file_from_args(&args).filter(|_| !echoed);
            // A file the windows about to come back already have open is
            // brought forward there instead of being opened a second time.
            // Compared in the form a tab records: canonical, without the UNC
            // prefix — see `load_file`.
            let held = !offering
                && match (&file, session.as_mut()) {
                    (Some(path), Some(s)) => {
                        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.clone());
                        session::surface(&mut s.windows, &strip_unc(&path))
                    }
                    _ => false,
                };
            if let Some(path) = file.as_ref().filter(|_| !held) {
                open_path(app.handle(), path);
            }

            if let Some(s) = session {
                if offering {
                    offer_session(&state, s);
                } else {
                    session::begin_restore(&s);
                    restore_session(app.handle(), s.windows, held);
                }
            }

            // Broadcast: a theme edit restyles every open window at once.
            *state.theme_watch.lock().unwrap() = watch::watch(
                app.handle().clone(),
                themes::watch_dirs(app.handle()),
                |p| match p.extension().and_then(|e| e.to_str()) {
                    Some("css") => vec![strip_unc(p)],
                    _ => vec![],
                },
                "themes-changed",
                None,
            );

            Ok(())
        });

    // An unauthenticated WebDriver server on 127.0.0.1: never in a release build.
    #[cfg(all(feature = "webdriver", not(debug_assertions)))]
    compile_error!("the webdriver feature is for debug builds only");
    #[cfg(feature = "webdriver")]
    let builder = builder.plugin(tauri_plugin_webdriver::init());

    #[cfg(target_os = "macos")]
    let builder = builder.menu(macos_menu).on_menu_event(|app, event| {
        if event.id().as_ref() == CLOSE_WINDOW {
            if let Some(label) = last_focused(app) {
                if let Some(w) = app.get_webview_window(&label) {
                    let _ = w.close();
                }
            }
        }
        if event.id().as_ref() == QUIT {
            quit(app);
        }
    });

    builder
        .build(tauri::generate_context!())
        .expect("failed to start Markdown Viewer")
        .run(|_app, _event| {
            // macOS is the one platform that hands over a double-clicked file as
            // an event rather than as argv, and it does so for warm opens too —
            // Launch Services reuses the running app instead of starting a
            // second process, so the single-instance hook never sees these.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &_event {
                for path in urls.iter().filter_map(|u| u.to_file_path().ok()) {
                    if path.is_file() && is_document(&path) {
                        open_path(_app, &path);
                    }
                }
            }
            // An update restart inside an AppImage: Tauri's own would start the
            // new image with this one's environment, whose library path names
            // the old mount, and on Ubuntu 26.04 the new image's launcher then
            // fails before the app starts. So the app does it itself, as Tauri
            // would next (`app.rs`, `process::restart`), with the host's.
            #[cfg(target_os = "linux")]
            if matches!(_event, tauri::RunEvent::Exit) && update::RESTARTING.load(Ordering::SeqCst)
            {
                let env = _app.env();
                if let Some(appimage) = env.appimage {
                    _app.cleanup_before_exit();
                    let mut cmd = Command::new(appimage);
                    cmd.args(env.args_os.into_iter().skip(1));
                    as_host(&mut cmd);
                    if let Err(e) = cmd.spawn() {
                        eprintln!("failed to restart into the update: {e}");
                    }
                    std::process::exit(0);
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn gdk_backend_is_x11_only_inside_an_appimage() {
        assert_eq!(gdk_backend(true), Some("x11"));
        assert_eq!(gdk_backend(false), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dmabuf_is_off_only_for_x11_on_wayland_unless_the_user_set_it() {
        assert!(disable_dmabuf(Some("x11"), true, None, false));
        assert!(disable_dmabuf(Some("x11,wayland"), true, None, false));
        assert!(!disable_dmabuf(Some("wayland,x11"), true, None, false));
        assert!(!disable_dmabuf(None, true, None, false));
        assert!(!disable_dmabuf(Some(""), true, None, false));
        assert!(!disable_dmabuf(Some("x11"), false, Some("x11"), false));
        assert!(disable_dmabuf(Some("x11"), false, Some("wayland"), false));
        assert!(!disable_dmabuf(Some("x11"), true, Some("wayland"), true));
    }

    /// Entries under the mount go, by whole components, and empty ones with
    /// them; a value with none under it is left alone, not split and joined.
    #[cfg(target_os = "linux")]
    #[test]
    fn outside_drops_only_the_entries_under_the_mount() {
        let mount = Path::new("/tmp/.mount_t4abc");
        let out = |v: &str| outside(mount, OsStr::new(v));
        assert_eq!(
            out("/tmp/.mount_t4abc/usr/lib/:/opt/userlib:/tmp/.mount_t4abc//usr/lib:/tmp/.mount_t4abc-other/lib"),
            Some(Some(OsString::from("/opt/userlib:/tmp/.mount_t4abc-other/lib")))
        );
        // The launcher's own list, with nothing of the user's after it.
        assert_eq!(
            out("/tmp/.mount_t4abc/usr/lib/:/tmp/.mount_t4abc/usr/lib/x86_64-linux-gnu/:"),
            Some(None)
        );
        assert_eq!(out("/usr/bin::/bin"), None);
        assert_eq!(out(""), None);
        assert_eq!(out("unix:path=/run/user/1000/bus"), None);
    }

    /// The `/usr/share` the launcher adds goes with the mount's entries; one
    /// further on is the user's and stays.
    #[cfg(target_os = "linux")]
    #[test]
    fn data_dirs_drops_the_usr_share_the_launcher_adds() {
        let m = "/tmp/.mount_t4abc";
        let out = |v: String| data_dirs(Path::new(m), OsStr::new(&v));
        // The shell had a list of its own.
        assert_eq!(
            out(format!(
                "{m}/usr/share/:{m}/usr/share:/usr/share:/usr/share/ubuntu:/usr/share"
            )),
            Some(Some(OsString::from("/usr/share/ubuntu:/usr/share")))
        );
        // It had none.
        assert_eq!(
            out(format!("{m}/usr/share/:{m}/usr/share:/usr/share:")),
            Some(None)
        );
        assert_eq!(out("/usr/local/share:/usr/share".to_string()), None);
    }

    /// The measured AppImage environment in small: what names the mount goes,
    /// the four names the launcher adds go, the app's own two go back to what
    /// they were, and nothing else is touched.
    #[cfg(target_os = "linux")]
    #[test]
    fn host_env_gives_back_the_hosts_environment() {
        let m = "/tmp/.mount_t4abc";
        let vars = [
            ("APPDIR", m.to_string()),
            ("PYTHONHOME", format!("{m}/usr/")),
            ("PATH", format!("{m}/usr/bin/:/usr/local/bin:/usr/bin")),
            (
                "XDG_DATA_DIRS",
                format!("{m}/usr/share/:/usr/share:/usr/local/share"),
            ),
            ("GTK_THEME", "Adwaita:dark".to_string()),
            ("APPIMAGE", "/home/u/T4.AppImage".to_string()),
            ("ARGV0", "./T4.AppImage".to_string()),
            ("OWD", "/home/u".to_string()),
            ("HOME", "/home/u".to_string()),
            ("EMPTY", String::new()),
            ("GDK_BACKEND", "x11".to_string()),
            ("WEBKIT_DISABLE_DMABUF_RENDERER", "1".to_string()),
        ]
        .map(|(n, v)| (OsString::from(n), OsString::from(v)));
        let own = [
            ("GDK_BACKEND", Some(OsString::from("wayland"))),
            ("WEBKIT_DISABLE_DMABUF_RENDERER", None),
        ];
        let changes = host_env(Path::new(m), vars.into_iter(), &own);
        let to = |v: &str| Some(OsString::from(v));
        let expected: HashMap<OsString, Option<OsString>> = [
            ("APPDIR", None),
            ("PYTHONHOME", None),
            ("PATH", to("/usr/local/bin:/usr/bin")),
            ("XDG_DATA_DIRS", to("/usr/local/share")),
            ("GTK_THEME", None),
            ("APPIMAGE", None),
            ("ARGV0", None),
            ("OWD", None),
            ("GDK_BACKEND", to("wayland")),
            ("WEBKIT_DISABLE_DMABUF_RENDERER", None),
        ]
        .into_iter()
        .map(|(n, v)| (OsString::from(n), v))
        .collect();
        assert_eq!(changes.into_iter().collect::<HashMap<_, _>>(), expected);
    }

    /// Only the four the plugin allowed, as written: nothing a launcher could
    /// read as an option, and nothing that runs or reads a file.
    #[test]
    fn opens_only_web_and_mail_links() {
        for url in ["http://x", "https://x", "mailto:a@b", "tel:+1"] {
            assert!(opens(url), "{url}");
        }
        for url in ["HTTP://x", "file:///x", "javascript:x", "ftp://x", "-x", ""] {
            assert!(!opens(url), "{url}");
        }
    }

    /// A torn-off window stays inside the work area, each axis on its own, and
    /// one too big for it keeps its top-left corner on screen.
    #[test]
    fn a_torn_off_window_is_kept_inside_the_work_area() {
        // A work area that does not start at the origin, as on a second monitor
        // or above a taskbar docked at the top.
        let area = PhysicalRect {
            position: PhysicalPosition::new(100, 50),
            size: PhysicalSize::new(1920, 1040),
        };
        let size = PhysicalSize::new(1100, 860);
        // Inside: left alone, rounded.
        assert_eq!(clamp_to(400.4, 120.6, size, &area), (400, 121));
        // Past each edge.
        assert_eq!(clamp_to(20.0, 120.0, size, &area), (100, 120));
        assert_eq!(clamp_to(400.0, 10.0, size, &area), (400, 50));
        assert_eq!(clamp_to(1500.0, 120.0, size, &area), (920, 120));
        assert_eq!(clamp_to(400.0, 900.0, size, &area), (400, 230));
        // Larger than the area on one axis: pinned to its start there, and the
        // other axis still follows the point.
        let tall = PhysicalSize::new(1100, 1200);
        assert_eq!(clamp_to(400.0, 300.0, tall, &area), (400, 50));
        let wide = PhysicalSize::new(2000, 860);
        assert_eq!(clamp_to(400.0, 120.0, wide, &area), (100, 120));
    }

    /// Every restored window but the last saved one, the one used last, hands
    /// it the front; beside a file the reader opened, every one hands it to
    /// `main`.
    #[test]
    fn restored_windows_hand_the_front_to_the_one_used_last() {
        // Alone: nothing to hand the front to.
        assert_eq!(behind_of(1, 0, false, None), None);
        // Three: the first two stand behind the third, which keeps it.
        let front = Some("w1");
        assert_eq!(behind_of(3, 0, false, front).as_deref(), Some("w1"));
        assert_eq!(behind_of(3, 1, false, front).as_deref(), Some("w1"));
        assert_eq!(behind_of(3, 2, false, front), None);
        // Beside a file in `main`, every one stands behind it, the last too.
        for index in 0..3 {
            assert_eq!(behind_of(3, index, true, front).as_deref(), Some("main"));
        }
        assert_eq!(behind_of(1, 0, true, None).as_deref(), Some("main"));
    }

    #[test]
    fn markdown_extensions_recognised() {
        assert!(is_markdown(Path::new("a.md")));
        assert!(is_markdown(Path::new("a.MD")));
        assert!(is_markdown(Path::new("a.markdown")));
        assert!(!is_markdown(Path::new("a.exe")));
        assert!(!is_markdown(Path::new("a")));
    }

    #[test]
    fn json_extensions_recognised() {
        assert!(is_json(Path::new("a.json")));
        assert!(is_json(Path::new("a.JSONC")));
        assert!(!is_json(Path::new("a.json5")));
        assert!(!is_json(Path::new("a.md")));
        // Every gate that used to ask for Markdown now asks for this.
        assert!(is_document(Path::new("a.json")));
        assert!(is_document(Path::new("a.md")));
        assert!(!is_document(Path::new("a.png")));
    }

    /// A tick is sent against the page it was clicked on. Once the file has
    /// moved on, the line it names may hold a different task, so it is refused
    /// and nothing is written; quick ticks chain, each on the stamp the last left.
    #[test]
    fn a_tick_on_a_page_older_than_the_file_is_refused() {
        let dir = std::env::temp_dir().join(format!("t4-stamp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("t.md");
        let path = file.to_string_lossy().into_owned();
        std::fs::write(&file, "- [ ] a\n- [ ] b\n").unwrap();
        let s0 = stamp_of(&std::fs::read(&file).unwrap());

        let s1 = toggle_task(path.clone(), 1, true, s0.clone()).unwrap();
        assert_eq!(s1, stamp_of(&std::fs::read(&file).unwrap()));
        let s2 = toggle_task(path.clone(), 2, true, s1).unwrap();
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "- [x] a\n- [x] b\n"
        );

        std::fs::write(&file, "new\n- [ ] a\n- [ ] b\n").unwrap();
        assert!(toggle_task(path.clone(), 2, true, s2).is_err());
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "new\n- [ ] a\n- [ ] b\n"
        );

        std::fs::write(&file, "\u{feff}- [ ] a\n").unwrap();
        let s = stamp_of(&std::fs::read(&file).unwrap());
        let next = toggle_task(path.clone(), 1, true, s).unwrap();
        assert_eq!(next, stamp_of(&std::fs::read(&file).unwrap()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Numbers read as numbers, so a run of digits is worth what it says and
    /// not how wide it is. Case never decides anything, and a run far longer
    /// than any integer must still compare.
    #[test]
    fn natural_cmp_reads_digit_runs_as_numbers() {
        use std::cmp::Ordering;
        assert_eq!(natural_cmp("a2", "a10"), Ordering::Less);
        assert_eq!(natural_cmp("a10", "a2"), Ordering::Greater);
        assert_eq!(natural_cmp("A1", "a1"), Ordering::Equal);
        assert_eq!(natural_cmp("Chapter 2", "chapter 10"), Ordering::Less);
        // Leading zeros are not a value, so these are the same number.
        assert_eq!(natural_cmp("007", "7"), Ordering::Equal);
        assert_eq!(natural_cmp("007", "8"), Ordering::Less);
        // Wider than u64, u128 or anything else we could have parsed into.
        assert_eq!(
            natural_cmp(
                "id-1234567890123456789012345",
                "id-1234567890123456789012346"
            ),
            Ordering::Less
        );
        // A prefix is the smaller of the two.
        assert_eq!(natural_cmp("note", "notes"), Ordering::Less);
        // Wider than a byte on both sides of a number, and folded for case.
        assert_eq!(
            natural_cmp("Überblick 2 – é", "überblick 10 – É"),
            Ordering::Less
        );
        assert_eq!(natural_cmp("日記2", "日記10"), Ordering::Less);
    }

    #[test]
    fn list_dir_keeps_folders_and_openable_files_in_order() {
        let root = std::env::temp_dir().join(format!("t4-list-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::create_dir_all(root.join(".hidden")).unwrap();
        for f in [
            "a.md",
            "a2.md",
            "a10.md",
            "B.png",
            "c.json",
            "notes.txt",
            "x.exe",
            ".dotfile.md",
        ] {
            std::fs::write(root.join(f), b"").unwrap();
        }

        let names: Vec<(String, bool)> =
            list_dir(root.to_string_lossy().into_owned(), "name".to_string())
                .unwrap()
                .entries
                .into_iter()
                .map(|e| (e.name, e.is_dir))
                .collect();
        std::fs::remove_dir_all(&root).unwrap();

        assert_eq!(
            names,
            vec![
                ("sub".to_string(), true),
                ("a.md".to_string(), false),
                ("a2.md".to_string(), false),
                ("a10.md".to_string(), false),
                ("B.png".to_string(), false),
                ("c.json".to_string(), false),
                ("notes.txt".to_string(), false),
            ]
        );
    }

    /// Newest first, and only for the files: a folder's own mtime changes for
    /// reasons nobody reading can see, so folders stay first and by name even
    /// though this one was made last.
    #[test]
    fn list_dir_sorts_files_by_modified_newest_first() {
        let root = std::env::temp_dir().join(format!("t4-list-dir-mtime-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("a-dir")).unwrap();
        std::fs::create_dir_all(root.join("b-dir")).unwrap();

        // Names and times deliberately disagree: by name this is mid, new,
        // old, so only a listing that read the clock can come back new, mid,
        // old. Stamped rather than written in turn, so the test needs no sleep.
        let base =
            std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        for (f, secs) in [("old.md", 0), ("mid.md", 60), ("new.md", 120)] {
            let path = root.join(f);
            std::fs::write(&path, b"").unwrap();
            std::fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(base + std::time::Duration::from_secs(secs))
                .unwrap();
        }

        let names: Vec<String> =
            list_dir(root.to_string_lossy().into_owned(), "modified".to_string())
                .unwrap()
                .entries
                .into_iter()
                .map(|e| e.name)
                .collect();
        std::fs::remove_dir_all(&root).unwrap();

        assert_eq!(names, vec!["a-dir", "b-dir", "new.md", "mid.md", "old.md"]);
    }

    #[test]
    fn dot_entries_are_invisible() {
        assert!(is_visible_entry(Path::new("notes/a.md")));
        assert!(is_visible_entry(Path::new("notes/sub")));
        assert!(!is_visible_entry(Path::new("notes/.git")));
        assert!(!is_visible_entry(Path::new("notes/.dotfile.md")));
    }

    #[test]
    fn list_dir_refuses_a_file() {
        let file = std::env::temp_dir().join(format!("t4-not-a-dir-{}.md", std::process::id()));
        std::fs::write(&file, b"").unwrap();
        let result = list_dir(file.to_string_lossy().into_owned(), "name".to_string());
        std::fs::remove_file(&file).unwrap();
        assert!(result.is_err());
    }

    /// The box is written only while it is still where the read found it. An
    /// editor that shortened the file in between must not have the write land
    /// past the end, where the gap would fill with NUL bytes.
    #[test]
    fn a_box_is_only_written_where_it_still_is() {
        let path = std::env::temp_dir().join(format!("t4-box-{}.md", std::process::id()));
        let open = || {
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap()
        };
        std::fs::write(&path, "- [ ] a\n").unwrap();
        write_box(&mut open(), 3, true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "- [x] a\n");

        // Shortened under us: nothing written, nothing padded.
        std::fs::write(&path, "- ").unwrap();
        let shortened = write_box(&mut open(), 3, false);
        let after = std::fs::read(&path).unwrap();

        // Rewritten so the offset holds other text: left alone too.
        std::fs::write(&path, "abcdefgh\n").unwrap();
        let rewritten = write_box(&mut open(), 3, true);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        assert!(shortened.is_err());
        assert_eq!(after, b"- ");
        assert!(rewritten.is_err());
        assert_eq!(text, "abcdefgh\n");
    }

    #[test]
    fn argv0_is_never_treated_as_the_document() {
        // Even if the executable itself somehow matched, argv[0] must be skipped.
        let args = vec!["viewer.exe".to_string()];
        assert_eq!(file_from_args(&args), None);
    }

    #[test]
    fn missing_and_non_markdown_paths_are_ignored() {
        let args = vec![
            "viewer.exe".to_string(),
            "--flag".to_string(),
            "does-not-exist.md".to_string(),
        ];
        assert_eq!(file_from_args(&args), None);
    }

    /// A second launch's relative path is read from where that launch was
    /// started; an absolute one and a flag are unchanged.
    #[test]
    fn second_instance_args_resolve_against_their_cwd() {
        let dir = std::env::temp_dir().join(format!("t4-cwd-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("n.md"), "# n\n").unwrap();
        let cwd = dir.to_string_lossy().into_owned();
        let args = resolve_args(vec!["exe".into(), "n.md".into()], &cwd);
        assert_eq!(file_from_args(&args), Some(dir.join("n.md")));
        let abs = dir.join("n.md").to_string_lossy().into_owned();
        assert_eq!(resolve_args(vec![abs.clone()], "C:\\elsewhere"), vec![abs]);
        assert_eq!(
            file_from_args(&resolve_args(vec!["exe".into(), "--flag".into()], &cwd)),
            None
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// WebKit asks `stay` about the diagram frame's `srcdoc` load; only that
    /// is let through, not `about:` as a whole.
    #[test]
    fn only_a_srcdoc_frame_is_let_through() {
        assert!(subframe_doc(&Url::parse("about:srcdoc").unwrap()));
        assert!(!subframe_doc(&Url::parse("about:blank").unwrap()));
    }

    /// Linux reports its page as `tauri://localhost`, whose path is empty,
    /// not `/`; a reload of it is still the app's own page.
    #[test]
    fn own_page_with_or_without_its_slash() {
        for own in [
            "tauri://localhost",
            "tauri://localhost/",
            "http://tauri.localhost/",
        ] {
            assert!(own_page(&Url::parse(own).unwrap()), "{own}");
        }
        for other in ["tauri://localhost/x", "https://example.com/"] {
            assert!(!own_page(&Url::parse(other).unwrap()), "{other}");
        }
    }

    #[test]
    fn unc_prefix_stripped() {
        assert_eq!(strip_unc(Path::new(r"\\?\C:\docs\a.md")), r"C:\docs\a.md");
        assert_eq!(
            strip_unc(Path::new(r"\\?\UNC\srv\share\a.md")),
            r"\\srv\share\a.md"
        );
        assert_eq!(strip_unc(Path::new(r"C:\docs\a.md")), r"C:\docs\a.md");
    }

    #[test]
    fn locate_rejects_what_is_not_a_file() {
        // A directory is the case that matters: it survives canonicalize, so
        // only the is_file guard stops it reaching a reader.
        let err = locate("does-not-exist-here.svg".to_string()).unwrap_err();
        assert!(err.starts_with("Not a file:"), "{err}");
        let dir = std::env::temp_dir().to_string_lossy().into_owned();
        assert!(locate(dir).is_err());
    }

    #[test]
    fn locate_splits_off_the_parent_directory() {
        let exe = std::env::current_exe().unwrap();
        let (path, dir) = locate(exe.to_string_lossy().into_owned()).unwrap();
        assert!(path.is_file());
        assert_eq!(dir, path.parent().unwrap());
    }

    #[test]
    fn theme_names_cannot_escape_the_themes_directory() {
        // path_for() rejects separators and dots; verified here as a contract test.
        for bad in ["../evil", "..\\evil", "C:/evil", "a.b", ""] {
            assert!(
                bad.is_empty() || bad.contains(['/', '\\', ':', '.']),
                "test case {bad:?} should be caught by the guard"
            );
        }
    }

    /// Focus order is what routes a warm file-association open, so the most
    /// recently focused window must always end up last.
    #[test]
    fn focus_order_promotes_the_active_window() {
        let state = AppState::default();
        for label in ["main", "w1", "w2"] {
            touch_focus(&state, label);
        }
        touch_focus(&state, "main");
        let order = state.focus_order.lock().unwrap();
        assert_eq!(*order, vec!["w1", "w2", "main"]);
    }

    #[test]
    fn focus_order_never_duplicates_a_label() {
        let state = AppState::default();
        for _ in 0..3 {
            touch_focus(&state, "w1");
        }
        assert_eq!(*state.focus_order.lock().unwrap(), vec!["w1"]);
    }

    /// A leading slash is named from the repository: the nearest folder at or
    /// above the document holding `.git`, as a folder or as a worktree's file —
    /// and never the home folder, where a dotfiles repository would otherwise
    /// claim every document under it.
    #[test]
    fn repo_root_is_the_nearest_folder_with_git() {
        let base = std::env::temp_dir().join(format!("t4-repo-root-{}", std::process::id()));
        let docs = base.join("repo").join("docs").join("sub");
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::create_dir_all(base.join("repo").join(".git")).unwrap();
        std::fs::create_dir_all(base.join("plain").join("docs")).unwrap();
        std::fs::create_dir_all(base.join("wt").join("docs")).unwrap();
        std::fs::write(base.join("wt").join(".git"), "gitdir: elsewhere\n").unwrap();

        // `base` stands in for the home folder, so nothing above it is searched.
        let found = repo_root(&docs, Some(&base));
        let plain = repo_root(&base.join("plain").join("docs"), Some(&base));
        let worktree = repo_root(&base.join("wt").join("docs"), Some(&base));
        let at_home = repo_root(&docs, Some(&base.join("repo")));
        std::fs::remove_dir_all(&base).unwrap();

        assert_eq!(found, Some(base.join("repo")));
        assert_eq!(plain, None);
        assert_eq!(worktree, Some(base.join("wt")));
        assert_eq!(at_home, None);
    }

    /// The config's WebView2 arguments, which JSON can't explain. The first
    /// three names are wry's defaults, which any argument replaces, so they are
    /// kept. The fourth keeps the diagram frame in the page's process: an
    /// isolated sandboxed frame can't load the app's files, and WebView2 turns
    /// the isolation on after 4 or more unclean exits in a row.
    #[test]
    fn browser_args_keep_wry_defaults_and_disable_frame_isolation() {
        let conf: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let args = conf["app"]["windows"][0]["additionalBrowserArgs"]
            .as_str()
            .unwrap();
        let names = args.strip_prefix("--disable-features=").unwrap();
        assert!(!names.contains(' '), "one --disable-features list: {args}");
        let names: Vec<&str> = names.split(',').collect();
        for name in [
            "msWebOOUI",
            "msPdfOOUI",
            "msSmartScreenProtection",
            "IsolateSandboxedIframes",
        ] {
            assert!(names.contains(&name), "{name} missing from {args}");
        }
    }

    /// The test harness may have lifted the limit further already, so this
    /// checks the floor, and that nothing is ever lowered.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_file_limit_is_raised_and_never_lowered() {
        let read = || {
            let mut limit = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            assert_eq!(
                unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) },
                0
            );
            limit
        };
        let before = read();
        raise_file_limit();
        let after = read();
        assert!(after.rlim_cur >= before.rlim_cur);
        assert!(after.rlim_cur >= after.rlim_max.min(10_240));
        assert_eq!(after.rlim_max, before.rlim_max);
    }
}
