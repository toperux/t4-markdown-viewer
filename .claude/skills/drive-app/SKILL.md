---
name: drive-app
description: Launch the T4 Markdown Viewer debug build and drive it for real — run JS in the page, click elements, take screenshots, and answer the native Open / Select Folder dialogs, on Windows (WebView2/CDP), Linux (WebKitGTK/WebDriver) or macOS (WKWebView/in-app WebDriver). Use whenever a UI change needs checking in the running app, for smoke tests, screenshots, theme checks, or reproducing a frontend bug, even if the user only says "try it" or "does it work". The frontend has no test harness, so this is the only way to see behaviour instead of assuming it.
---

# Driving the app

`cargo test` covers only Rust. The frontend (`src/app.js`, a plain script, no
bundler) is checked by launching the debug exe with WebView2 remote debugging
on and talking Chrome DevTools Protocol to it. That is Windows; on Linux,
follow `linux.md` in this folder instead for steps 1, 2, 4 and 5, and on macOS
`macos.md` — step 3 and the page-level gotchas below (JSON documents, keyboard
scrolling, `#content`, `state.themes`, timing a render, one call at a time)
apply to all three.

Last walked, native dialogs apart, on Windows 11 26H2 (build 26300) with
WebView2 158 against 1.9.4. Older gotchas' versions were not recorded.

Sections: 1. Before launching · 2. Launch · 3. Drive · 4. Native dialogs ·
5. Clean up · Other gotchas (from there to the end of the file).

Scripts in `.claude/skills/drive-app/scripts/` (run from the repo root):

- `cdp.mjs` — `node cdp.mjs <port> eval "<js>"` | `click "<css selector>"` |
  `shot <out.png>` | `key <Key> <vk>` (a real key press, e.g. `key ArrowRight 39`)
  | `drag "x,y x,y …"` (press at the first point, move through the rest, release
  at the last; client CSS px). Uses Node 24's global `WebSocket`; nothing to
  install.
- `dialog.ps1` — answers the native open dialog: `-ProcId <pid> -Path <path>`,
  `-Cancel`, or `-Dump`.
- `cdpraw.mjs` — `node cdpraw.mjs <port> <method> [jsonParams]`: sends one raw
  CDP command to the first tauri page, for methods `cdp.mjs` has no verb for
  (e.g. `Page.crash`).
- `click.ps1` — `-ProcId <pid> -X <x> -Y <y>`: brings the process's window to
  the front and sends a real OS left click at screen coordinates, for buttons
  CDP input events can't reach (a browser error page).
- `winshot.ps1` — `-Out <path.png> [-Exe <path>]`: captures the debug app's
  main window with `PrintWindow` and prints its screen rect, for finding
  screen coordinates to feed `click.ps1`.
- `sendkeys.ps1` — `-ProcId <pid> [-Hwnd <handle>] -Keys <SendKeys string>`:
  brings the process's main window (or `-Hwnd`'s) to the front and types
  through the OS (`^r` is Ctrl+R), so WebView2's browser accelerators see a
  real key press — CDP's `Input.dispatchKeyEvent` goes straight to the
  renderer and skips them. Refuses (exit 2) unless that window is really in
  front; see *Real OS keystrokes* below.
- `drag-corner.ps1` — `-Hwnd <handle>`: resizes a window as a user would, by
  dragging its bottom-right corner up to its top-left, and prints the client
  size left. The only way to test a minimum size — see *Window size* below.
- `second.ps1` — `-Path <arg>`: launches a second instance naming `<arg>`, from
  PowerShell so a UNC path keeps its leading `\\`.

A helper written for one run lives in that session's scratchpad and goes with
it. Copy it here if a later run will want it.

## 1. Before launching

- **On Windows, drive the app on the Windows VM, not the owner's PC.** The
  owner works on the PC, and a walk pops up windows, takes focus and touches
  app data. Send the walk to the VM's Remote Control session
  (`md-viewer-win` in `ListAgents`) with a self-contained brief. Builds,
  `cargo test` and other gates that open no window still run on the PC. Ask
  before driving any UI on the PC.
- **Leave the user's viewer open; rename the debug build instead.**
  Single-instance locks on the app identifier (`{identifier}-sim`), so a debug
  exe built from `tauri.conf.json` as-is hands its argv to the installed app
  (`%LOCALAPPDATA%\T4 Markdown Viewer\t4-markdown-viewer.exe`) and exits. Build
  with an override and the two run side by side:

  ```bash
  TAURI_CONFIG='{"identifier":"com.montevirgen.t4-markdown-viewer.audit"}' \
    cargo build --manifest-path src-tauri/Cargo.toml
  ```

  A plain `cargo build` afterwards restores the real identifier; tauri-build
  re-runs when `TAURI_CONFIG` changes. Only a test that needs the real
  identifier justifies closing the user's app, and that's their call, so ask.
  Note its window title first (`Get-Process t4-markdown-viewer | select
  MainWindowTitle`), because a plain relaunch doesn't restore tabs.
- **Settings are shared too.** Theme, open mode and the update toggle live in
  `%APPDATA%\t4-markdown-viewer\config.json`. Back it up to the scratchpad now:
  `selectTheme`, the light/dark button and F8 all write it. The user's viewer
  stays open and may save its own changes meanwhile, so at the end restore it
  only if the debug app changed it — diff the live file against the backup
  first, and copy back only that change.
- **So is the session.** `session.json` sits beside it, and with the user's
  `"reopen": "restore"` the first debug launch brings back *their* windows and
  then writes over the file. Back it up too, and set `"reopen": "off"` in
  `config.json` before the first launch unless session restore is the thing
  under test. Restore both at the end. When restore *is* under test, delete the
  live `session.json` after backing it up, and again between probes: a session
  left by the last probe comes back in place of the file named on the command
  line.
  **A subagent may not be able to set it.** The auto-mode sandbox has refused
  an agent's edit of `config.json` as destructive, even with the user's go-ahead
  in chat. Don't route around it: back up both files first, then ask the user to
  set `"reopen": "off"` by hand. At the end, diff the live `config.json` against
  the backup; if only `reopen` differs, copying the backup back (a restore, not
  an edit) has been allowed.
- **Port.** `netstat -ano | grep 9222`. t4-git-ui often holds 9222; use 9223.
- **Build.** Use the `TAURI_CONFIG` command above, and rebuild after every
  `src/` edit: frontend assets are embedded at build time. Themes are copied into
  `target/debug/themes/` and the exe prefers that copy, so after editing
  `src-tauri/themes/*.css` rebuild or copy them across. A plain `cargo build`
  restores the real identifier, so don't run one until you're done.

## 2. Launch

In the background, since it doesn't exit:

```bash
WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223 \
  "<repo>/src-tauri/target/debug/t4-markdown-viewer.exe" [file.md]
```

Then, in a separate call (a `taskkill … && launch` chain aborts when nothing was
running): wait ~5 s, get the PID with `Get-Process t4-markdown-viewer | select
Id,Path` (`dialog.ps1` needs it), and take a first screenshot. Read the PNG. A
blank frame means the page never loaded.

## 3. Drive

`app.js` isn't a module, so its top-level names are page globals:

- state: `tabs`, `activeId`, `activeTab()`, `state` (`.theme`, `.themes`,
  `.folder`), `els` (cached elements), `pickerOpen`
- actions: `openTab(path)`, `openDocument(path)`, `closeTab(id)`,
  `openFolder(path)`, `closeFolder()`, `showFolder()`, `applyTheme(name)` (not
  saved), `selectTheme(name)` (saved), `toggleThemeMode()`

Names drift; grep `src/app.js` before relying on one.

Use `click` rather than `el.click()` inside `eval` when the handler needs a real
user gesture: clipboard writes, and anything that opens a native dialog.
`Input.dispatchMouseEvent` counts as one; a scripted `.click()` may not.

Check visibility through computed style, not `hidden` alone. Much of the UI is
shown by CSS selectors (e.g. `#sidebar[data-tree="empty"] ~ main .hint-empty`).
`checkVisibility()` covers an ancestor hidden by CSS too; a check of the
element's own `display` and `[hidden]` ancestors called `.hint-error` visible
inside a hidden `.empty-browse`:

```js
const v = (s) => !!document.querySelector(s)?.checkVisibility();
```

Read every screenshot you take. For theme work, also measure: loop
`applyTheme` over `state.themes` and read computed colours. That leaves the
user's setting alone, and numbers like contrast ratios catch what a glance at
fifteen screenshots misses.

Pass paths into `eval` with forward slashes (`F:/x/y`). Backslashes go through
bash quoting and then JS string escaping, and one layer too few turns `\n` into
a newline.

## 4. Native dialogs

`#empty-open-btn`, `#empty-folder-btn`, `#sidebar-name`, the bar's Open button
and Ctrl+O open the real Windows dialog, which CDP can't see. `dialog.ps1` finds
it (a `#32770` window owned by the app's PID), sets its name box with
`WM_SETTEXT` and sends the OK or Cancel command. It uses Win32 because UI
Automation doesn't expose that box or those buttons.

```bash
node .claude/skills/drive-app/scripts/cdp.mjs 9223 click "#empty-open-btn"
powershell -NoProfile -ExecutionPolicy Bypass -File .claude/skills/drive-app/scripts/dialog.ps1 -ProcId <pid> -Path 'F:\path\to\file.md'
```

- The file dialog closes after one call.
- The **folder picker needs two**: the first navigates into the typed folder,
  the second (`-Path ''`) selects it.
- `-Cancel` presses Cancel. `-Dump` lists the dialog's edit boxes and buttons,
  for when Windows changes the layout.
- The script's last line says whether the dialog is still open. Confirm the
  outcome with `eval` (`tabs`, `state.folder`, `pickerOpen` back to `false`).

## 5. Clean up

1. Close it gracefully where you can: `appWindow.close()` through `cdp.mjs
   eval` in each window, or the window's ×. Otherwise `taskkill //PID <pid>`.
   The double slash matters: MSYS mangles `/PID` into a path. If the process
   is still there after the plain kill, add `//F`; every forced kill counts
   as a crash in WebView2's crash streak (see *Other gotchas*).
2. Only after the process is gone, since it may write on exit: diff the live
   `config.json` against the backup, and if the debug app changed it, copy
   back only that change, not the whole backup. Re-read the file to confirm.
   `session.json` is the other way round: after a run with `"reopen": "off"`
   it is **gone**, not changed: `setup` in `main.rs` discards the file at
   every launch that is not offering it (`"ask"`), and `"off"` never writes
   another. Copy the backup back whole and `cmp` the two.
3. If you closed the user's viewer, reopen it detached:
   `powershell -NoProfile -Command "Start-Process '<path>\t4-markdown-viewer.exe'"`.
   A background bash job would die with the session. To bring back the file it
   had open, add `-ArgumentList '\"<file path>\"'`.

## Other gotchas

- **WebView2's crash streak.** Each unclean exit (a crash, `taskkill //F`)
  adds one to `variations_crash_streak` in the profile's
  `EBWebView\Variations` file, mirrored in `Local State`; a clean close
  doesn't reliably lower it (once a fully clean run reset 6 to 0; in other
  runs it stayed). From 4 in a row WebView2 drops Edge's server config and
  Chromium's own defaults apply. Surprises are possible, so a walk that fails
  oddly after many forced kills should read the streak first. Reset it with
  the app closed: set it to 0 in
  both files (the `Variations` file wins over `Local State` once).

- **Spaces in paths.** The repo sits under `_ pet projects`. Wrap repeated
  script calls in a shell function that passes `"$@"`, not in a command stored
  in a variable: an unquoted `$D -Path …` split the script path at the space,
  and every dialog call failed.

- **Window size.** `core:window:allow-set-size` isn't granted, so resize with
  Win32 `MoveWindow` from PowerShell — but `MoveWindow` ignores the window's
  minimum size and will happily set it smaller. Test a minimum with a real
  corner drag instead (`drag-corner.ps1`).
- **Measuring `ch`.** Take it from a `width: 100ch` box divided by 100, not
  from a "0" span's `getBoundingClientRect()`: the span's box is snapped to
  1/64 px, so in Palatino it read 8.40625 against a CSS `ch` of 8.395 (0.13%
  wider; the snapping is inferred from the numbers), enough to put "1 px under
  a switch width" past it and fake a mismatch.
- **A reload comes back with the window's last-reported tabs**:
  `location.reload()` reopens whatever the window last reported, so a clean
  page needs a fresh relaunch, not a reload.
- **Driving the crash screen.** CDP `Page.crash` (raw command — `cdpraw.mjs`)
  puts WebView2 on "This page is having a problem"; a real OS click on its
  Refresh button (`click.ps1`, with the window rect from `winshot.ps1`) drives
  the recovery, since CDP can't see or click that page.
- **Stubbing or delaying one IPC command to test a race.** Wrap
  `window.chrome.webview.postMessage` and hold back messages naming the
  command you want to stall — `__TAURI_INTERNALS__.invoke` is non-writable
  and the CSP blocks the IPC `fetch`, so Tauri falls back to `postMessage`.
  E.g. a `set_session` that never answers holds a window in `closing`.
  **Reinstall it over the true native function.** A wrapper guarded by "skip
  if already installed" was once found bypassed mid-run — `postMessage` native
  again after overlapping CDP calls — and a held `load_file` then stayed
  pending for good. Keep the native one once (`w.__trueOrig ??=
  w.chrome.webview.postMessage`) and install the wrapper over that in every
  script.
- **Real OS keystrokes for reload and Back accelerators.** CDP key events
  skip WebView2's browser accelerators; F5/Ctrl+R and Alt+←/→ need a real
  keystroke through `sendkeys.ps1` (`SetForegroundWindow` + `SendKeys`), not
  `key` in `cdp.mjs`.
  **It refuses rather than guess:** Windows' foreground lock can refuse the
  switch while reporting success, and keys would then go to whatever window has
  focus — the user's editor or terminal. So the script checks that the target
  is the foreground window just before typing, and exits 2 with `REFUSED`
  otherwise; stop there, don't retry blind. With several windows, pass the one
  you mean with `-Hwnd`. Alt+←/→ as the app's own shortcut (`onKeydown` → `go`)
  also works as a CDP key event with `modifiers: 1`; only the webview's own
  accelerators need the OS.
- **Never install a local NSIS build on the owner's PC.** The installer takes
  its folder and uninstall entry from the product name, not the identifier, so
  it installs over the owner's viewer whatever identifier it is built with
  (tauri-cli 2.12.1's template, read 2026-12-05). Uninstalling it then removes
  the viewer's *Open with* entries and, if asked to delete application data,
  the folder with its settings, session and themes. On the PC, test an
  installer in Windows Sandbox. The Windows VM may take the install.
- **Git Bash collapses a leading `\\` in an argument**, so a UNC path passed
  to a second instance on the command line arrives mangled. Launch a second
  instance naming a UNC path with `second.ps1` instead.
- **A dead host's failure cache is unreliable.** Windows caches a failed
  `canonicalize`/connect for a while, but a repeat probe against the same
  host is not reliably fast — use a fresh IP per probe rather than assuming
  the second call is cheap.
- **Clipboard.** Seed it with `powershell Set-Clipboard -Value x` and read it
  back with `Get-Clipboard -Raw`. The copy-section button uses a promise-valued
  `ClipboardItem`; that's been checked on WebView2 only.
- **Cross-window tab drag** can be driven from one window's CDP session:
  `Input.dispatchMouseEvent` accepts coordinates outside the viewport, and
  pointer capture on `#bar` keeps delivering them. Map the target window's
  screen position into the source's client CSS px with `invoke("window_origin")`
  on both. The windows mustn't overlap, because Rust uses `WindowFromPoint`,
  and for the same reason nothing else may sit above the target: call
  `appWindow.setFocus()` in both windows first, or VS Code lying over it takes
  the drop and the drag quietly cancels. With a single tab the strip is hidden
  and the drag handle is `els.docName`.
- **Waiting for the app to exit.** Watch the spawned child's `exitCode`, not
  `tasklist | find`: that reported the process gone while it was still running,
  so a probe restored `session.json` before the app wrote over it.
- **The page holds only the Tauri permissions it uses** (`capabilities/default.json`
  lists them; no `core:default`). Anything else rejects with "… not allowed":
  window getters (`isMaximized` — read `IsZoomed` from Win32 instead),
  `event.emit`, `app.getVersion`, `setSize`. A new window/event call in `app.js`
  needs its permission added there, and callers that catch and log fail silently.
- **Several windows.** `CDP_PAGE=<n> node cdp.mjs …` picks the nth tauri page in
  `/json/list` (default 0). The order is not the window order —
  `eval "appWindow.label"` says which window a page is.
- **One CDP call at a time.** Two Bash calls driving the app in parallel race
  on the active tab and on native dialogs: an `#open-btn` click during another
  call's `openTab` loop opened nothing. Chain dependent steps in one call.
- **`state.themes` holds objects**, not names — loop `applyTheme(t.name)`.
- **`await applyTheme(…)`.** It is async: rules appended to `els.themeStyle`
  right after an un-awaited call are wiped when its stylesheet lands. Check an
  appended rule took (`getComputedStyle(document.documentElement).colorScheme`,
  say) before trusting it.
- **Emulated media lasts as long as its connection.** `cdpraw.mjs
  Emulation.setEmulatedMedia` reverts the moment the script exits. Set it,
  wait and read in one script that holds the socket. A `change` event fires
  only on a real transition, so on a dark host step through `light,dark`.
- **Instrumentation piles up.** Listeners or wrappers installed by one `eval`
  stay for every later one; installing them again double-counts. A reload
  (`location.reload()`) clears them, though it brings the window's tabs back
  (see *A reload comes back…* above). Set up once after it.
- **JSON documents** (`json.rs`): `button.fold` toggles `aria-expanded`, its
  body is `nextElementSibling.nextElementSibling`; `button.more[data-range]`
  fetches a chunk. Scroll the button into view before `click` — it sits at
  the end of a long line and the `pre` scrolls sideways. A document too heavy
  to fold (`MAX_FOLD_WEIGHT`) has no `button.fold` at all; that is not a bug.
- **A page that may hang.** `cdp.mjs` waits for ever, so wrap the call:
  `timeout 65 node cdp.mjs 9223 eval "…"` exits 124 when the page never
  answered. The host process goes on reading `Responding: True` — the page
  lives in the `msedgewebview2` children, and that is where its memory is too
  (`Get-Process t4-markdown-viewer,msedgewebview2 | select Name,Id,WS,CPU`;
  the big one is the renderer). Kill with `//F`, and use a fresh launch for
  the next probe. Write results to a notes file as they come.
- **Timing a render.** Separate `eval`s, so a partial result survives and the
  slow stage is named: `invoke("load_file", …)` and keep `d.html` on `window`
  (Rust); `el.innerHTML = html` on a detached `div` (parse); `appendChild` then
  read `offsetHeight` (style + layout). Only then `openTab` for the app's own
  path.
- **Keyboard scrolling is animated.** Wait ~1 s after `key` before reading
  `scrollLeft`/`scrollTop`, or the rest of the move shows up in the next
  reading as drift on the wrong axis. An arrow press is 40 px.
- **Focus checks need the viewer really in front.** A check that depends on
  keyboard focus or `:focus-visible` reads falsely good, or falsely bad, unless
  the debug window is the OS foreground window: one launched in the background
  and never activated keeps `document.hasFocus()` true and never goes inactive,
  and an inactive one reads `:focus-visible` false. Bring it in front first
  (`keybd_event(0)`, then `SetForegroundWindow`, from PowerShell; confirm with
  `GetForegroundWindow`). To make it inactive, launch a window of your own (a
  WinForms form in a `powershell` you start) and kill it by its own PID — not
  a Notepad, whose window may open in the user's own Notepad process.
- **`#content` is hidden on the empty screen**, so anything appended to it
  measures `offsetHeight` 0 and lays nothing out. Open a document first and
  check `els.content.offsetHeight > 0`.
