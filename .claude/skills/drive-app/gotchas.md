# Driving the app: other gotchas

Contents: WebView2's crash streak · Spaces in paths · Window size ·
Measuring `ch` · A reload comes back… · Driving the crash screen · Stubbing or
delaying one IPC command · Git Bash and a leading `\\` · A dead host's failure
cache · Clipboard · Cross-window tab drag · Waiting for the app to exit · The
Tauri permissions · Several windows · One CDP call at a time · `state.themes` ·
`await applyTheme(…)` · Emulated media · Instrumentation piles up · JSON
documents · A page that may hang · Timing a render · Keyboard scrolling · Focus
checks · `#content` on the empty screen.

Windows notes for `SKILL.md` in this folder; its *Last walked* line is their
stamp too. The page-level ones (JSON documents, keyboard scrolling, `#content`,
`state.themes`, timing a render, one call at a time) apply on Linux and macOS
too. *Real OS keystrokes* and the NSIS rule are in `SKILL.md`.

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
