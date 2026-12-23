# Closed items — t4-markdown-viewer

Items ticked in `open-items.md`, moved here with their notes so that file lists only what is
still to do. Same sections as there; a newly closed item goes at the end of its section.

## Needs a decision

- [x] **Reply to and close issue #1, "Cannot open folder"** (macOS, opened 2026-09-10, no
  comments). The reporter wanted to open a whole folder from the start screen. The
  "Open a folder…" button beside "Open a file…" (10c7458) shipped in 1.5.8, and a5e5fef (1.5.9)
  points to the sidebar once a folder is open. The reply is public, so the owner posts it or
  approves it. Ask the reporter to confirm the Mac update item below too.
  *Closed 2026-09-11 with a comment that also asks about the Mac update.*
- [x] **Delete the stale branches.** None holds work missing from `main`; each was squashed in.
  *Deleted 2026-09-11. Tips, for the reflog: e2bcf54, 1158096, cab1798, 244463f, 03e8c27,
  97bfa6b.*
  - local: `backup-pre-fixup`, `backup-pre-plandoc`, `backup-pre-squash`,
    `backup-pre-theme-squash`, `session-restore`, `cross-platform`
  - remote: `origin/cross-platform`
- [x] **Frontend tests, or not.** `src/app.js` has no automated tests, and the UI is only ever
  checked by hand with the `drive-app` skill. Features with manual checks only: sidebar filter,
  update from Settings, sidebar folder switching, the folder picker, the empty-screen hints.
  A harness means adding Node tooling, which the repo has avoided so far.
  *Decided 2026-09-11: stay manual. `drive-app` is the check, and the repo stays free of Node
  tooling.*
- [x] **Dependabot security updates are on.** Round 2 left `automated-security-fixes` off on
  purpose, but it was enabled when checked on 2026-09-11. `ci.yml` runs only on pushes to
  `main`, so every Dependabot PR (security fix or version bump) goes unchecked until it's
  merged, and CI runs on `main` only after that. Options: keep it, turn it off, or have CI run on
  Dependabot's branches.
  *Settled by the code review (9910b77, 1.5.11): `ci.yml` now runs on `pull_request` too, so
  Dependabot PRs get the full matrix before merge. Security updates stay on. Proof: PR #3's
  checks ran (and failed, see Bugs).*
- [x] **A stale Reopen offer can outlive the session it describes** (added 2026-09-17, 1.6.3).
  With **Ask me each time**: ignore the offer, open a file, then close that tab. The empty
  screen comes back with the Reopen button still on it, and pressing it restores the session
  Rust is still holding in memory — even though `session.json` was overwritten by the file you
  opened seconds earlier. Arguably a courtesy rather than a fault: the stash is intact and
  nothing else can reach it. Options: leave it, or hide the button the first time this window
  opens anything.
  *Decided 2026-09-24: hide it. `show()` in `app.js` now hides the button whenever anything
  but the empty screen goes up. Driven on the debug build under `"reopen": "ask"`: the offer
  showed at launch ("Reopen 2 tabs in 1 window"), was gone once a file opened, and stayed gone
  after that tab closed; on a fresh launch, pressing it still restored both tabs.*
- [x] **Later does not cancel an update that has started** (added 2026-09-20, from #5 of
  `archive/reviews/code-review-2026-09-20.md`). Pressing **Update now** and then **Later** closes the
  dialog, but the download carries on and the app still restarts under the reader. Since
  769cd54 a reopened dialog says an install is under way; nothing makes Later mean it. Options:
  leave it (the reader did ask for the update), relabel the button to **Hide** once a download
  is running, or make it cancel — which needs the updater plugin's download to be abortable,
  unchecked.
  *Decided 2026-09-24: relabel. The button reads **Hide** from the moment an install starts,
  on a reopened dialog too, and **Later** again if it fails. Driven on the debug build with a
  faked `state.update` and a real `runUpdate()`, which Rust refused as there is nothing newer
  than 1.6.6: Later → Hide (Update now disabled) → Hide on reopen → Later after the failure.
  A review the same day found another window's already-open dialog kept Later and an enabled
  Update now; `setInstalling` now sets the flag and both buttons together, in every window, as
  the broadcast arrives. Driven with two windows: w1's open dialog went Later → Hide (Update
  now disabled) on main's `update-progress`, and back on `update-failed`.*
- [x] **A launch that dies mid-restore loses the whole session** (added 2026-09-21, found
  answering the crash-loop question below). `setup` discards `session.json`
  before it restores, and a window writes it again only once its document is laid out; a
  process that goes down in between leaves no file, so the next launch is the empty screen —
  the documents that were fine went with the one that was not. That is also exactly what stops
  a bad document coming back for ever. Options: leave it (one lost session for a guaranteed way
  out), or discard only once the first window has reported, and count failed restores so a
  second one in a row starts fresh.
  *Decided 2026-09-24: a third option — offer instead of restore. `setup` no longer discards a
  session it is about to put back; it rewrites it marked `restoring` (`session::begin_restore`),
  saves keep the mark while any restored window is still loading, and the file is consumed as
  before once the last one reports with nothing loading (`settled` on `set_session`). A launch
  that finds the mark offers the session with the Reopen button whatever the setting bar off
  (`session::offers`) — except one started on a file, which has no empty screen to offer on,
  so the file takes the session's place as under `ask` (the owner chose that over restoring
  beside the file, which would reload a crashing document on every double-click). The first drive found the mark cleared 0.5 s into a Reopen: the click's
  focus report landed mid-load, hence `settled`. Driven on the debug build under
  `"reopen": "restore"` with a 400,000-deep JSON as the active tab:*
  - *killed 3.2 s into the restore: the file was still there, marked, both tabs in it;*
  - *the relaunch showed "Reopen 2 tabs in 1 window" and loaded nothing;*
  - *Reopen pressed, killed 2 s in: still marked, offered again on the next launch;*
  - *Reopen pressed and left: the mark cleared at 6.7 s, once the document was on screen;*
  - *an ordinary restore of two light documents marked and cleared within 0.1 s, and the
    launch after it restored as usual.*

## Bugs

- [x] **#9 A JSON chunk ends on source bytes only, never on how much HTML it has become**
  (added 2026-09-20, `archive/reviews/code-review-2026-09-20.md`; `json.rs`, `emit` / `finish` /
  `more`). A 900 KB deeply nested file renders to 38 MB of HTML with 77k `more` buttons.
  A stopgap put a 64 MB ceiling on one render — a refusal, and a fallback to the first chunk for
  a re-render — which bounds the damage without fixing it: the 34–38 MB cases still go to the
  webview whole. The real fix is a second way to end a chunk, and it has to let a re-render
  stop at the same place, which a budget in source bytes cannot say.
  *Measured 2026-09-20 (smoke check Z, debug build):* `"[\n"`×150,000 + `1` + `",\n]"`×150,000,
  750 KB. `load_file` alone: 3.35 s, 33.9 MB of HTML, no `more` button. Opened as a tab: the
  page never answered CDP again — `shownToken === renderToken` and `document.title` both
  unanswered across three tries, more than 140 s in all — so the scroll test never ran. The
  host process still read `Responding: True` at a 51 MB working set, which is the host alone:
  the page lives in the `msedgewebview2` children, not measured. Killed by hand. Whether it
  would ever have finished is unknown. A 2 MB file of the same shape is refused with the error
  panel and the app stays responsive, so the ceiling itself works.
  *Planned to be parked; promoted by the owner 2026-09-21 because check Z hung. A constructed
  file, not one met in the wild — but the tab it makes is unusable, and a window is one page,
  so its other tabs go with it. Next step: a design for ending a chunk on output, then a plan.*
  *Fixed 2026-09-21 — d952d02, the stopgap squashed in with it
  (`archive/plans/json-fold-weight.md`) — and "a second way to end a
  chunk" turned out to be the wrong theory. Two spikes (tables in the plan) found that size is
  cheap and depth alone is cheap: what the webview pays for is lines × the `.fold-body` spans
  open around them, about half a second and 0.7 GB a million; 300,000 lines inside 256 spans
  never lay out, and `display: contents` does not help. So `json.rs` now adds that weight up
  as it renders, and past `MAX_FOLD_WEIGHT` (2 million) makes the render again with no fold
  markup: plain brackets, everything else as ever, cut in the same places. A `more` chunk
  weighs itself from its real depth in the document (`depth_at`). Measured on the debug build
  afterwards, as load / parse / attach + layout, renderer working set, all opening as a tab in
  under a second and answering at once:*
  - *the file above (750 KB, 150,000 deep): 17.9 MB of HTML, flat — 1.7 s / 0.3 s / 1.1 s,
    1.2 GB. Before: never answered.*
  - *50,000 deep: 0.6 s / 0.1 s / 0.4 s, 0.5 GB. Before: 77 s to parse alone.*
  - *the 2 MB, 400,000-deep file the ceiling used to refuse: now rendered, 47.6 MB flat —
    4.7 s / 0.8 s / 3.2 s, 2.5 GB.*
  - *the biggest flat first chunk a real file makes (`[1],` a line, 27 MB of HTML, 105,000
    folds kept): 2.7 s / 0.3 s / 1.8 s, 2.0 GB.*
  - *three documents built to sit just under the budget — 1,100 deep; 3,000 fold controls 256
    deep; 110,000 lines 16 deep — attach in 1.0 s, 1.0 s and 1.7 s (0.8–1.6 GB), so a fold
    control weighs no more than a line and the budget means what it says.*
  - *a 300-deep file keeps all 300 folds, a 2,000-deep one shows none and loses no text,
    folding and `more` work, and a re-render after a `more` stops where it did, folds intact.*
- [x] **Text contrast across the themes.** First seen as white text on the Dracula accent
  buttons (1.37–2.41). A full audit on 2026-09-11 (every visible text element, all 15 themes,
  8 UI states) found it went wider: accent-coloured text, opacity-dimmed hints, Solarized's UI
  text, the sidebar filter's placeholder, and several document colours.
  *Fixed on 2026-09-11. The owner chose to keep the upstream palettes faithful:*
  - *App chrome, every theme: three optional tokens in `base.css` (`--ui-on-accent`,
    `--ui-accent-text`, `--ui-fg-muted`), each set per theme only where the default failed.*
  - *Invented document colours: the `-blue` heading tint (#5a86e0 → #4d73c1), secondary text
    in dracula-blue and dracula-green, comments in dracula-blue, secondary text and syntax
    colours in sakura, comments in tufte.*
  - *Solarized's UI text colour (`--ui-fg`, chrome only, not the document) also moved, because
    the upstream base00/base0 fell short: light #657b83 → #576a71, dark #839496 → #93a1a1
    (Solarized base1).*
  - *Hover and selection no longer lay a grey fill under text, since the fill cut contrast
    below AA where a colour had little headroom. The active tab takes the page's colour and a
    soft glow in the text colour over its accent underline, and a hovered tab gets a faint
    underline; hovered sidebar rows, the folder name and Open-menu items get a thin accent
    outline instead. The tab close × uses the dimmed text colour instead of 55% opacity (which was
    about 2.1:1).*
  - *The `@supports not (color-mix)` fallback for macOS 10.15's WebKit is gone as of 2026-09-12:
    it set `color` and `opacity` on a hand-maintained list of elements, which clobbered the
    opaque `--ui-fg-muted` that Sakura and Solarized define and already missed `.tab-close`.
    `minimumSystemVersion` is 13.0 now, so every supported WebKit has `color-mix()`.*
  - *Left failing on purpose, because they're upstream colours:*
    - *Solarized's document and syntax colours (light body text is 4.13).*
    - *Solarized's dimmed text is nearly as strong as its normal UI text (4.61 vs 4.63),
      because nothing fits between 4.5 and the text colour.*
    - *Dracula's #6272a4 for comments, blockquotes and footnotes (3.03).*
    - *The Visual Studio Light+ syntax colours in azure-devops and azure-devops-blue (4.17–4.41
      on the #f4f4f4 code background).*
- [x] **The debug app ignored a normal close while Settings was open.** In the 2026-09-11 smoke
  run, `taskkill //PID` (WM_CLOSE) did nothing for 5+ s with the Settings dialog open, and
  `//F` worked. The installed 1.5.9 closed normally that day with no dialog open. Neither `src/`
  nor `src-tauri/src/` has a close-request handler. Unconfirmed. To reproduce: launch, open
  Settings, then close with the window's X and with `taskkill`. If the X fails too, it's a real
  bug.
  *Not reproduced on 2026-09-11. Three later normal closes with Settings open each exited
  within 1 s. One of them replayed the original run: native dialogs, folder switches, Check now.
  Reopen this if it happens again.*
- [x] **Dependabot's cargo PR #3 fails all three CI legs** (opened 2026-09-12, seen 2026-09-13).
  The group bumps seven crates; `comrak` 0.54 → 0.55 deprecates
  `Extension::tagfilter` (removed in 0.56), and clippy's `-D warnings` turns the deprecation
  at `render.rs:18` into an error. Needs a code change on top of the bump, not a merge. The
  other six (dialog, single-instance, opener, updater plugins, `dirs` 6 → 7, `windows-sys`
  0.59 → 0.61) are untested until comrak compiles.
  *Fixed 2026-09-24 in 61f05b0 (`archive/plans/cargo-group-bump.md`): the PR's Cargo files taken
  whole, `tagfilter` dropped, and `iframes_do_not_survive` widened to all nine tags it used to
  filter (`tagfiltered_tags_do_not_survive`). `tagfilter` was a no-op here — `render.unsafe_`
  is off, so raw HTML never reaches its filter; 12 documents rendered identically with it on
  and off. After the bump clippy's only error was that line, so `windows-sys` 0.61 and `dirs`
  7 compiled as they were; `dirs` 7's one behaviour change is `preference_dir` on Windows,
  which the app does not call. Renders of every `examples/*.md`, the README, both item files
  and an autolink edge-case sample were byte-identical before and after. Smoke pass on the
  debug build: boots themed; the saved theme is read back (same config dir); kitchen-sink
  renders; 18 recovered anchors, and `#f14` scrolls 0 → 6465; a task tick writes back; Check
  now says "You are up to date."; a tab dragged into another window's strip lands there
  (`w1` 2 tabs, `main` 1). PR #3 closes by itself once `main` is pushed. comrak 0.55 also
  fixes two autolink DoS issues (GHSA-xg9p-p4jc-c46g), and `autolink` is on. The updater's
  2.11 changes (a Windows installer spawn failure now errors) first run on the update after
  the one that installs this build.*
- [x] **A restored scroll position degraded once, unreproduced** (added 2026-09-17, 1.6.3).
  During the 1.6.3 drive run a tab recorded `scrollY: 1500`, and some minutes later the same
  entry read 500 with nothing having touched that window. Two later runs round-tripped 3000
  exactly, cold restore included, so it is not the obvious suspect (a render clamping the
  offset while the document is still short, which the scroll listener would then write back).
  No theory. Reopen with a reproduction; the cost if real is landing in the wrong place once,
  after which the wrong value sticks.
  *2026-09-20: #4 of the review is a mechanism that fits — `rememberScroll` banked the outgoing
  page's offset onto the incoming entry when a second tab switch landed before the first had
  loaded. Fixed in 0cbadf1. Leave open until a release has gone by without a recurrence.*
  *Closed 2026-09-25: two releases have gone by (1.6.7, 1.6.8), and the owner's in-app update
  brought tabs, windows and scroll positions back as they were. No recurrence seen. Reopen with
  a reproduction.*
- [x] **`toggle_task` can NUL-pad the file if an editor truncates it between the read and the
  seek** (an accepted limit from the 2026-09-12 review). The pre-fix behaviour
  (truncate-then-write) was worse.
  *Lifted 2026-09-25, at the owner's call: the only limit that could damage a document.
  `write_box` now reads the three bytes around the offset through the handle that writes, and
  writes only if they are still `[ ]`, `[x]` or `[X]`; otherwise the reader sees "changed on
  disk since it was read; try again". What is left is the instant between that check and the
  write. The new test was red first on the old logic — it wrote into a shortened file — and
  also covers a file rewritten so the offset holds other text.*
- [x] **`check_for_update` sends one request per window when several boot together; the
  negative cache only helps windows that open later** (an accepted limit from the 2026-09-12
  review).
  *Lifted 2026-09-25, at the owner's call — more common since 1.6.3, when every restored
  multi-window session started booting its windows together. The check now holds an async
  lock (`AppState.update_check`): the first window asks, the rest wait and read its cached
  answer. Counted with a temporary log on the debug build, booting a 3-window session: 3
  requests before, 1 after.*
- [x] **Two concurrent config saves are each atomic, but the pair is last-writer-wins** (an
  accepted limit from the 2026-09-12 review).
  *Retired 2026-09-25: it cannot happen inside the app. Every config writer is a synchronous
  command, and Tauri runs those on the main thread one at a time. Measured with a temporary
  probe holding each save open 300 ms, while two windows fired all five setters at once: every
  save on `ThreadId(1)` ("main"), never two at a time. `write_json`'s comment, which said two
  windows could be inside it at once, now gives the real reason for its unique temp name — an
  update snapshot writing from the install task beside the main thread's saves.*
- [x] **A link with a leading slash is resolved against the document's folder** (an accepted
  limit from the 2026-09-20 review, #8).
  *Lifted 2026-09-25 (320dcaa): `/docs/guide.md` and `/assets/logo.png` are taken from the root
  of the git repository the document sits in, as GitHub does — the nearest folder above holding
  `.git`, a worktree's `.git` file included, but never the home folder or a drive root. The
  asset scope grows to that root so such a picture loads. Outside a repository nothing changed.
  Driven on the debug build: a page two folders down in a scratch repository opened
  `/docs/guide.md` in place and showed `/assets/pic.png` (`naturalWidth` 128); the same page in
  a folder with no repository kept `repo: null` and resolved under its own folder.*
- [x] **Closing a window inside the 500 ms report wait loses the last of it** (an accepted limit
  from session restore, 1.6.3).
  *Lifted 2026-09-25 (21384f3) for a window closed by its X button, the macOS menu, or a tab
  dragged out of it: the page holds the close until its last report is sent, and Rust destroys
  the window anyway after 2 s (`CLOSE_WAIT`) if the page never answers. Measured on the debug
  build, scrolling to 3000 and posting `WM_CLOSE` to the window 50 ms later: `session.json`
  said `scrollY` 0 without the listener and 3000 with it, closing in about 110 ms. A page made to
  spin for 8 s still closed after 2073 ms. Dragging a window's only tab into another window
  still closed the empty window. A Cmd+Q, a kill or a shutdown still lose the wait; that
  remainder stays under Accepted limits. (Cmd+Q fixed 2026-09-29.)*
- [x] **#18, the superseded case: an `openFolder` overtaken by a newer one keeps its
  unverified pick** (an accepted limit from the 2026-09-20 review; the closed-mid-listing case
  was fixed in 74f2192).
  *Lifted 2026-09-25 (dd05778), at the owner's call. Two ways in: a tab switch overtakes a pick
  whose listing then fails, and the tab keeps the dead folder; or a second pick overtakes the
  first and fails, and falls back to the first — never verified — instead of the folder that
  worked. `listTree` now says whether its own listing failed even when a newer one has the
  tree, so an overtaken call puts its tab back, and each tab's folder from before the calls
  still out (`folderBefore`) is what a failed pick falls back to. Driven on the debug build with
  an unreachable share (fails after 21 s): both cases left the tab on the dead share before
  the fix and on the repo folder after; closing mid-listing still reverts with the filter
  blank, and a plain pick still lands canonical.*
- [x] **#23: a file-association open in the instant a window is closing is dropped** (an
  accepted limit from the 2026-09-20 review).
  *Lifted 2026-09-25 (d08e9d6), at the owner's call. The review's fix — drop the label from
  `focus_order` at `CloseRequested` — was turned down because `session::save` orders windows by
  it; `AppState.closing` holds the label instead, from `CloseRequested` to `Destroyed`, and
  `last_focused` skips it. The gap had not grown with 21384f3 (close request to destroyed:
  13.2 ms before, 12.0 ms after), but a page too busy to answer now holds it for `CLOSE_WAIT`,
  which made it reproducible: one window, its page spinning, `WM_CLOSE`, then a second launch
  naming a file 300 ms later. Before the fix the file went to the dying window and the app
  exited with it; after, it opened in a new window and the app stayed up. A plain second
  launch still lands as a tab in the open window.*

- [x] **A second instance aborts on a file name that is not Unicode** (added 2026-09-26,
  found by the rpm check). With the app already running, launching it on `caf\xe9.md`
  (terminal or `gio launch`) aborts the new process — exit 134, `panicked at
  std/src/env.rs:878`. `tauri-plugin-single-instance` 2.4.5 forwards argv with
  `std::env::args()` (`platform_impl/linux.rs:77`), which panics on non-UTF-8; the release
  profile is `panic = "abort"`. Our own `args_os()` fix (#6) covers only the first instance.
  The running window is untouched and the file would not have opened anyway (#25); what the
  user may see is a crash reporter (ABRT, apport). A UTF-8 name as second instance works.
  Windows (`windows.rs:91`, an unpaired surrogate) and macOS (`macos.rs:88`) share the call.
  Options: (A) in `main`, before the builder, on Unix re-exec the app with the arguments
  converted lossily (~10 lines), so the plugin never sees a non-UTF-8 argument; (B) report
  it upstream and wait; (C) accept it. Reproduce: two instances in WSL, second on
  `$'caf\xe9.md'`.
  *Fixed 2026-09-26, 009d8c8 (option A, `docs/archive/plans/second-instance-non-unicode.md`):
  on Linux `main` first re-executes itself in place (`exec`, same PID) with every argument made
  Unicode lossily, so the plugin never sees a non-UTF-8 one. Three unit tests (Linux only).
  Proved in WSL Ubuntu on a debug build, each launch with its own config and data folders:
  before, the second instance panicked (`env.rs:878`, exit 101 under debug's unwind); after, a
  first instance on `caf\xe9.md` kept its PID with `caf\xef\xbf\xbd.md` in
  `/proc/<pid>/cmdline` and opened a window; a second on it exited 0 with the first window
  untouched; a second on `second.md` opened it. The AppImage's own runtime is the one path not
  run; it is under *First runs* in `open-items.md`. Remove the workaround once
  `tauri-plugin-single-instance` reads `args_os()` — check on each bump.*
  *Workaround removed 2026-11-10, 9761b62 (`archive/plans/drop-unicode-args-workaround.md`): the
  plugin has read `args_os()` and converted each argument lossily since 2.5.3 (in 1.8.6), on
  all three platforms. Walked on the Linux VM with 2.5.5: a first launch on `caf\xe9.md` opened
  the empty start screen, with the raw byte still in `/proc/<pid>/cmdline` (no re-exec) and no
  panic; a second on it exited 0 in 0.1 s with the first window untouched; a second on
  `second.md` opened it. Such a file is still ignored without a message, as before (#25). The
  AppImage was not run again: the re-exec inside its mounted image was why it needed its own
  check, and that is gone (the owner ruled no first run).*

- [x] **A diagram's `themeVariables`/`themeCSS` could style the whole app, not just its own
  drawing** (found in this plan's review; live since Mermaid diagrams shipped, 1.7.0). mermaid
  scopes a diagram's styles itself, wrapping them in `#<id>{…}` through stylis — but stylis
  reads a quoted string across newlines and the browser ends it at the first `"`, so a lone `"`
  in any `themeVariables` value (or `fontFamily`) turned the rest of mermaid's stylesheet into
  top-level rules. Measured: `%%{init: {"themeVariables": {"lineColor": "red\""},
  "themeCSS": "body { background: red } #content { display: none }"}}%%` on a plain flowchart
  turned the whole app red and hid `#content` (45 unscoped rules).
  *Fixed c241696, 2026-09-27 (`archive/plans/mermaid-pipeline.md`): every drawing's `<style>` is
  parsed the way the page will parse it (a `<style media="not all">` probe) and the diagram is
  refused unless every rule is scoped under its own root id; `@keyframes` stay exempt (the app
  defines none). Verified with the payload above plus a `fontSize` variant and a front-matter
  form, each refused with "This diagram's styles reach outside it, so it isn't drawn." and the
  page unchanged; a balanced `themeCSS` still draws. A first pass missed escaped and quoted
  brackets in a selector (`.a\(`, `[title="("]`), fixed in the same commit's fixup round: 7
  direct-call cases and 105 section-checks across three full passes (before the check, after it,
  after the bracket fix) all held clean, with no diagram newly refused.*
- [x] **The AppImage can't start on Ubuntu 26.04** (added 2026-10-07, the Tauri 2.12 plan's W12
  on the Linux VM: GNOME 50 Wayland, Mesa 26.0.8, libegl1 1.7.0). The web process aborts with
  "Could not create default EGL display: EGL_BAD_PARAMETER" and no window opens — on the dry
  run's AppImage and the released 1.7.2 alike, with or without `GDK_BACKEND=x11`,
  `WEBKIT_DISABLE_DMABUF_RENDERER=1` or `WEBKIT_DISABLE_COMPOSITING_MODE=1`. The AppImage
  bundles the `ubuntu-22.04` build host's `libwayland-client`, `-cursor`, `-egl` and `-server`
  (`release.yml:105` builds there); an extracted copy with those four moved out rendered and
  passed the smoke rows (measured). t4-git-ui hit the same (its `ee39631`: the host's Mesa
  `libEGL_mesa` needs symbols 22.04's libwayland-client 1.20 lacks) and ended with tauri-cli
  2.12.1, whose linuxdeploy `07333c6` leaves `libwayland-client` out itself (its `308c378`). An
  AppImage that can't start can't update itself, so a fix reaches new downloads only; the `.deb`
  and `.rpm` use the system's libraries (reasoned). Not measured: other distributions, and when
  it began. The 2026-09-28 Linux proof in `closed-items.md` was the debug build, not the
  AppImage. *Ruled by the owner 2026-10-07: fix next, through the deferred tauri-cli 2.12.1
  bump (`archive/plans/tauri-2.12.md`, Decision 2), ahead of the session-restore plan.*
  *Fixed 2026-10-07, 852a186 (`archive/plans/tauri-cli-2.12.md`): the release's tauri-cli goes
  2.11.4 → 2.12.1, whose bundler (2.10.1) fetches linuxdeploy `07333c6`, which leaves
  `libwayland-client` out; the step "Check the AppImage has no libwayland-client" fails a
  release that bundles it again; and inside an AppImage the app sets `GDK_BACKEND=x11` itself,
  as the old gtk hook did. Dry run 37587995352, walked on the same VM (live GNOME Wayland): the
  shipped AppImage opens its window, renders `kitchen-sink.md` (image and diagram), answers
  "Check now", runs its WebKit processes under `x11` as X11 clients, restores two windows at
  their exact positions, opens links and reveals files through the host, and a second instance
  on `$'caf\xe9.md'` exits 0; no GIO or undefined-symbol warnings (1.7.2 printed them). Its
  pickers start at home or the document's folder in both `startup-mode`s: `config::start_dir`
  always passes one (`config.rs:98-107`). Windows (the installer over a running two-window app,
  `/P /UPDATE /R`: closed, installed, restarted, both windows back) and the Mac (`.dmg`, same
  cert, no Gatekeeper prompt) passed their smoke walks.*
- [x] **Diagrams stop drawing on Windows after several unclean exits** (added 2026-10-10, the
  find walk on the Windows VM; `archive/plans/diagram-frame-isolation.md`). Every diagram stayed
  a code block with "The diagram renderer did not load." WebView2 counts unclean exits in a row
  (`variations_crash_streak` in the profile's `EBWebView\Variations` and `Local State`); from 4
  it drops Edge's server config, Chromium's `IsolateSandboxedIframes` comes on, and the
  sandboxed diagram frame, now in its own process, gets `ERR_CONNECTION_REFUSED` for
  `vendor/mermaid.min.js` and `diagram-frame.js`. Measured on one profile: streak 0-3 drew,
  4-7 failed; the shipped 1.7.4 failed 4/4 at streak 9. A fully clean run brought a streak of 6
  back to 0 once; in the probes, clean closes left it where it was.
  *Fixed 2026-10-10 (cb66dcd): `--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,IsolateSandboxedIframes`
  in `tauri.conf.json`'s window, passed by `spawn_window` to every other window (WebView2
  refuses a second window with other options: `HRESULT(0x8007139F)`). Walked on the Windows VM
  at streak 6: the main window, a Ctrl+N window, a torn-off tab and a restored three-window
  session all draw; at streak 0 the app behaves as 1.7.4; 1.7.4 at streak 6 still fails.*
- [x] **On macOS and Linux, a change of zoom could throw the page thousands of px where a
  line wrapped at the text being held** (found 2026-11-17 by the walk of
  `archive/plans/hidden-tab-place.md`; in every release since the document zoom, 1.9.1 to
  1.9.3). The place is kept by the caret at one point, and WebKit gives a caret no box at
  all where the new layout wraps the line exactly at it, before a space. The app read the
  box of all zeros as a move. Measured on 1.9.3 at such places: a change in one go 306 to
  72 570 px off on macOS and up to 74 485 px on Linux, a key's step 207 to 24 339 px, a live
  pinch 5 407 px between two frames, a scaled pinch's end up to 391 586 px. The README has
  170 to 820 such carets at a level; the one at the top of the view is among them in a few
  places in a hundred. Windows did not show it.
  *Fixed 2026-11-17 with the hidden tab's place (ruling 3 of its plan): where a caret has no
  box, the box of the character before it is taken, which a trial on macOS measured to be
  the caret's own to 0.0 px and to sit on the line that ends at the wrap. Walked at 50
  places on macOS and 61 on Linux: within 1 px on screen, by a key, under a pinch and for a
  tab that was away; unchanged on Windows, where the new branch never ran.*

## Deferred from the 2026-09-20 review

- [x] **Unchecked, from #2: can a file that kills the app bring it down again on every
  launch?** (added 2026-09-20; `session.rs` restore, `main.rs` `setup`). The review never
  traced whether `session.json` still names a document whose load aborted the process — if it
  does, `"reopen": "restore"` reopens it at startup and the app cannot be started without
  deleting the file by hand. d952d02 removes the one known way a document aborts the process
  (the unbounded reflow), so nothing is known to trigger this today; the question is whether
  the next such file would. A question, not a confirmed defect: the first step is to answer it
  — open a document, kill the process mid-session, relaunch with `"reopen": "restore"`, and
  read what comes back and what `session.json` held. One data point from the smoke pass:
  after the check Z kill, run with `"reopen": "off"`, `session.json` was not there at all.
  *Reopen when:* any document is found to crash or abort the app on load — #9's hang is the
  nearest thing so far, a hang rather than an abort — or session restore is next worked on.
  *Answered 2026-09-21: no, under `"reopen": "restore"`, measured on a debug build with a
  JSON file whose load takes 4.7 s and whose layout takes 3 more.*
  - *A tab is written to the session only after its document is laid out: `session.json`
    first named the file 9.8 s after `openTab`, the page having answered again at 9.0 s.
    Killed 1.5 s into the load, the file was never named and did not come back.*
  - *Killed once shown, it came back as the active tab — the restore doing its job.*
  - *Killed 2.5 s into that restore's load: `session.json` was already gone (`setup` discards
    it before restoring) and was not rewritten. The launch after that was the empty screen.
    So a document that kills or hangs the app on load costs one bad launch, not every one.*
  - *The price was that launch losing the whole session — its own item under* Needs a
    decision *above, fixed 2026-09-24. `"ask"` was not run; by the code the file stays, and
    so does the choice not to press Reopen.*
- [x] **#28 Anchor recovery misreads an `id=` inside another attribute's value** (added
  2026-09-20; `render.rs`, `attribute`). `<a href="p?a id=q" id="x"></a>` recovers no anchor,
  so `[…](#x)` links to nothing; every ordinary shape works. The fix is a scanner that skips
  quoted values. *Reopen when:* a document in the wild loses an anchor to it, or `attribute` is
  touched for any other reason.
  *Fixed 2026-09-24 in ff2eef6 (`archive/plans/anchor-attribute-scanner.md`), at the owner's
  call rather than a trigger. `attribute` now reads a tag as HTML does — a name, then an
  optional quoted or bare value skipped whole — and the first attribute of that name wins. It
  was worse than recorded: `<a title="the id=3 entry" id="x">` gave the wrong anchor, `#3`,
  not just none. Two deliberate changes ride along: a bare `id=a/b` is refused rather than cut
  to `a`, and an empty `id` falls back to `name`, as a browser does. Three tests, all red
  before; renders of every `examples/*.md` (the defect-96194 file's 18 raw anchors among them)
  and the README were byte-identical before and after.*

## Deferred from the 2026-09-25 review

- [x] **#37: the folder tree, menus and tab strip carry ARIA roles and a roving tabindex but no
  keyboard handling** (`docs/archive/reviews/code-review-2026-09-25.md`). No arrows/Enter/Space in the
  tree, no tab stop when no row is selected; arrow keys dismiss the menus; Enter/Delete do
  nothing on a focused tab. Reopen when keyboard or screen-reader use is asked for.
  *Done 2026-09-26, 70e935c: tree ↑/↓/←/→/Enter/Space and one tab stop, menus ↑/↓ and Esc/Tab
  back to their button, tabs ←/→/Enter/Space/Delete, and focus rings. Scope B (Home/End,
  type-ahead, `*`) not included.*
- [x] **#43: `write_json` renames without flushing**, so after a power loss NTFS can keep the
  rename but not the bytes, and `config.json` loads as defaults. Standard hazard, not
  reproduced. Reopen on a report of a session or settings lost after a crash or power cut.
  *Done 2026-09-26, folded into 7060f25: `write_json` now flushes before the rename.*
- [x] **#44: `core:default` grants more than the page uses** — tray, menus, and
  `image:allow-from-path`; `core:event:default` is listed twice. Matters only if script ever
  got into the page, which the CSP and `unsafe_` off prevent. Reopen with the next capability
  change.
  *Done 2026-09-26, a049765: the capability was trimmed to the 12 permissions the page
  actually uses.*
- [x] **#46: an action bump on the publish path first runs on a real tag.** Dependabot PRs only
  run `checks.yml`, and a dispatch skips `publish`. Reopen when a Dependabot bump touches
  `softprops/action-gh-release` or `download-artifact`.
  *Done in code 2026-09-26, 08606a8: a dry run now rehearses publish too — it drafts a release
  `dry-run-<run id>`, checks its assets against `dist/`, then deletes it. First real run is the
  pre-release dry run, tracked in `open-items.md`.*
  *2026-12-04: the trigger fired with `action-gh-release` 3.0.5 (`1d41605`). Dry run 47275646549 on
  `50bae7f` passed: the new action made the draft, and the run checked it against `dist/` and
  deleted it (`archive/plans/dependabot-prs-31-33.md`).*
  *2026-12-22: the trigger fired with `action-gh-release` 3.0.6 (`2ee1f48`). Dry run 50990987775 on
  `2ee1f48` passed: the new action made the draft, and the run checked it against `dist/` and
  deleted it (`archive/plans/dependabot-prs-36-37.md`). Publishing itself first runs on the next
  tag, as with every dry run.*
- [x] **#47: each `more` click re-reflows a one-line JSON file, up to 8× its size, per click.**
  Memory, not just time. Reopen on an out-of-memory report; N concurrent clicks hold N copies
  at once.
  *Done 2026-09-26, folded into e904196: `json_region` calls are now serialized, so quick
  "more" clicks don't each hold a reflowed copy at once.*
- [x] **#48: window routing and session saving have no tests** — only their pure helpers do,
  because they need an `AppHandle`. Mock-runtime tests for window routing and session saving —
  do next, after the 2026-09-25 fixes.
  *Done 2026-09-26, a049765: an 18-test mock-runtime harness for routing and session saving,
  with a per-thread temp data folder under test. Not reachable under the mock: adoption via
  the Win32 hit-test, frame placement, and more than one spawned window per test.*
- [x] **The sidebar stays closed after a reload or a session restore, although each tab still
  holds its folder** — `followTab` returns while `state.folder === null`, and boot has no path
  that reopens it. Predates the 2026-09-25 fixes.
  *Done 2026-09-26, folded into 7060f25: the session now records whether each window's sidebar
  was open, and a restore or reload reopens it.*
- [x] **Task 7's watch-call skip** — checked live 2026-09-26, no change: works as intended.
- [x] **Window labels swapping after a restore** — checked 2026-09-26, no change: by design.
  Windows are saved least-recently-focused first and the first goes to `main`; labels
  themselves are not saved.

- [x] **Task 15's release-pipeline hardening is done in code (08606a8) but not yet run.** Owner
  steps, in order: (1) ~~add the four signing secrets to the `signing` environment~~ done
  2026-09-25, repo copies left in place until step 5; (2) clear the
  `v0-rust-build` caches; (3) push; (4) a `workflow_dispatch` dry run on `main` and check it;
  (5) delete the four repo secrets and dry-run again; (6) turn on "require actions pinned to a
  full-length commit SHA". With the dry run, also: extract its AppImage (`--appimage-extract`)
  and check `usr/lib` against THIRD-PARTY-LICENSES' "Linux AppImage" section, `libjbig`
  included; and check that the dry run also rehearses publish (#46) — the draft release
  `dry-run-<run id>` was created, its assets matched `dist/`, and it was deleted.
  *Steps 2–4 done 2026-09-26: caches cleared, 15a4a2a pushed, dry run 36186470162 green on
  every job. Its log: six AppImage tools pinned `OK`; `tauri-cli v2.11.4` installed from
  crates.io on all three legs; no download in the Linux Bundle and sign; updater signatures on
  all three; Windows setup, app and uninstaller signed by `F06C…8151`, macOS bundle, tarball and
  dmg by `53effb03…`; the draft took all 16 `dist/` files, the check passed and deleted it, and
  no `dry-run-*` release or tag is left. The AppImage (WSL): runtime `dd6cebe`, extracts, 164
  libraries in `usr/lib` with `libjbig.so.0` among them, `libjbig0` the only package whose
  copyright lists GPL alone, and the extracted `AppRun` opens a `.md`.*
  *Step 5 done 2026-09-26: the four repo secrets deleted (the environment keeps all six), and
  dry run 36217793093 passed every job on the environment alone: updater signatures on all
  three legs, Windows signed by `F06C…8151`, macOS by `53effb03…`, and the publish rehearsal
  drafted, checked and deleted `dry-run-36217793093`.*
  *Step 6 done 2026-09-26 by the owner: `actions/permissions` reports
  `sha_pinning_required: true`. Closed.*

- [x] **Anyone who can push to main can sign with the project's keys** (added 2026-09-26, from
  the step-5 dry run). The `signing` environment limited which refs could use the updater
  key, the macOS certificate and the Certum OTP seed, not who pushed to them.
  *Done 2026-09-26 at the owner's call rather than accepted: the environment now requires the
  owner's approval (self-review allowed, as the only reviewer), so every Release run, tag or
  dispatch, waits at the build legs until approved. The release skill says how.*

## Deferred

- [x] **A heading's id can collide with the app's own element ids** (added 2026-09-26, found
  during the Mermaid work). comrak slugs headings into plain ids, and `base.css` styles the
  app's chrome by id: `## Image` became `<h2 id="image">`, picked up the image panel's
  `#image { height: calc(100dvh - …) }`, and rendered a screen tall — every build since
  0ab46fd (2026-08-24). An in-page `#tree` link was left to the browser, which went to the
  first element of that name: the sidebar's.
  *Fixed cfd1e00, 2026-09-26 (`archive/plans/heading-id-collision.md`): headings and `<a id>`
  targets render behind `user-content-`, as on GitHub; `docTarget` adds the prefix at the
  jump, and looks a bare name (footnotes, GitHub-style links) up inside the document only. A
  dead link does nothing; `#top` and `#` still scroll to the top. A test fails if an app id
  ever starts with `user-content-`, `fn-` or `fnref-`.*
- [x] **Settings' Done button sits below the fold on a short window** (added 2026-09-26,
  review loop; older than it). At an 860 px window height the dialog scrolls and Done is out
  of sight; Escape still closes it. Fix: keep the dialog's footer in view (sticky footer, or
  a capped scrolling body). Reopen with the next change to Settings.
  *Fixed ce940ff, 2026-09-27 (`archive/plans/cheap-deferred-fixes.md`): `#settings-actions` is
  now sticky at the bottom of the dialog's own scroll box, and `scroll-padding-bottom` keeps
  keyboard focus clear of it. Measured on the debug build: at 860 px Done's bottom went from
  960 (below the dialog's 804) to 787 (in view); at the app's real minimum, 420×320 by
  `drag-corner.ps1`, 286 is in view of 303. Layout at 1080 is unchanged (dialog height 960),
  and a Tab walk through Settings never lands a control under the footer.*
- [x] **A Gantt `click … href` link does nothing** (added 2026-09-27, Plan A.1 review). Gantt
  wires a task's `click` line through `bindFunctions`, called on the SVG mermaid draws into the
  page — and the app has never called it, since diagrams first drew. It could not now anyway: a
  diagram draws inside its own frame and reaches the page only as an SVG string. Other types'
  links (`<a xlink:href>`, which mermaid writes straight into the SVG) still work.
  *Fixed 910546d, 2026-09-27 (`archive/plans/mermaid-follow-ups.md`): the frame sends back
  mermaid's own sanitised `{taskId → url}` map alongside the drawing, and the page wraps each
  linked task's bar and label in an SVG `<a xlink:href>` for every URL except `about:blank`
  (mermaid's mark for one it did not trust) — the app's existing link handler decides the rest,
  as for a flowchart link. A task mermaid marked `clickable` but left unlinked loses the class,
  so it no longer looks like a link.*
- [x] **An OS light/dark flip doesn't redraw diagrams under a see-through theme** (added
  2026-09-26, review loop). `diagramLook` reads the page background composited on the
  dialog's `Canvas`, which follows the OS when a theme sets `color-scheme: light dark` and
  leaves its body transparent. Only a theme change triggers a redraw, so such a theme's
  diagrams keep the old palette until the next open. No bundled theme is built that way.
  Fix: a `matchMedia("(prefers-color-scheme: dark)")` change listener that calls
  `redrawDiagrams()`. Reopen when a custom theme reports it.
  *Fixed e0dd026, 2026-09-27 (`archive/plans/cheap-deferred-fixes.md`): a
  `matchMedia("(prefers-color-scheme: dark)")` change listener in `main()` calls
  `redrawDiagrams()` and refreshes `--page-bg`, once a theme has set it. The listener also
  covers a theme that restyles its body under its own `prefers-color-scheme` rule, not only a
  see-through page. Verified with CDP-emulated light/dark flips under both shapes: diagrams
  redraw to the page's side, `--page-bg` follows, an open overlay closes, nothing happens on a
  picture tab or the empty screen, and an opaque theme that ignores the OS is untouched. The
  overlay closes at the switch itself, and a diagram clicked in a look the page no longer has
  is brought up to date instead of opening in the old one; the next click opens it.*
- [x] **Diagrams in the theme's own colours** (added 2026-09-26, `archive/plans/mermaid-diagrams.md`).
  Diagrams take mermaid's `default` or `dark` palette by the theme's side, and the theme's body
  font; a Dracula or Solarized document gets the same diagram colours as any other dark or light
  one. Fix: mermaid's `base` theme, with `themeVariables` read from the theme's computed styles
  (page background, text, code background, link colour), then a contrast check by eye across
  all bundled themes. Reopen when a bundled theme's diagrams clash visibly, or someone asks.
  *Fixed efc2b50, 2026-09-27 (`archive/plans/mermaid-pipeline.md`): a Settings choice, "Follow
  the theme" (default) or "Mermaid's own", in Settings → Theme, shared by every window. Follow
  the theme reads a palette from the page background, prose text, code background and link
  colour (`diagramLook`), rotates category colours from the link colour by hue, and locks a
  diagram's own `theme`/`themeVariables`/`darkMode`/`fontFamily`/`themeCSS` while its
  `classDef`/`style` lines and a type's own colour options still work, as chosen by the author.
  Verified across all 15 bundled themes: every palette colour a valid hex, `initialize` throws
  on none of them, and category colours hold their 4.5:1 (or 3:1) target — lowest measured on
  Solarized light (3.066 against text) and Solarized dark (3.006), the two themes whose own text
  is already under 5:1 on their page. Radar's nested rings are drawn at 0.06 opacity rather than
  mermaid's 0.3 (an owner ruling in the fix round, b6b2798): mermaid's five nested, filled rings
  at 0.3 stack into a solid band on both sides of the curve.*
- [x] **Some Mermaid ids are the document's own names, not namespaced** (added 2026-09-26,
  third review of the Mermaid work). Swimlane clusters and state groups take the name written
  in the diagram as their id (`attr("id", t.id)` in the bundle). So a state named `icons` wears
  the app's `#icons { display: none }` and vanishes, and `[x](#tree)` with no such heading but
  a state named `tree` finds it in `#content`, sets `location.hash = "tree"`, and the browser
  scrolls to the sidebar's `#tree` instead. Needs a group named exactly like an app id. Fix:
  at warm time, rename every id in a diagram's SVG under the diagram's own id, and rewrite
  its `url(#…)` and `href="#…"` references to match (the overlay's rewrite is the model).
  Reopen when a real diagram hits it.
  *Fixed d730f11, 2026-09-27 (`archive/plans/mermaid-pipeline.md`): every id inside a diagram's
  SVG is renamed under its own root id at draw time (`renameIds`), and every `url(#…)`,
  `href="#…"` (except a `click` link, which names a document target, not part of the drawing),
  aria id list, and `<style>` selector or `url(#…)` referencing it is rewritten to match.
  Verified on `all-types.md`'s three swimlane sections: their `icons` groups, hidden before by
  the app's own `#icons { display: none }`, now show inside the drawing; a flowchart's
  `click A href "#heading-b"` still jumps to the heading, and `[to tree](#tree)` against a
  diagram group named `tree` does nothing.*
- [x] **The diagram cache empties itself past 200** (added 2026-09-26, third review; the
  `ponytail:` note at `DIAGRAMS_KEPT`). A document with more than 200 distinct diagrams
  redraws all of them on every open, save and return, and documents in one window that
  together pass 200 evict each other's. Fix: keep the most recently used instead of clearing
  (about five lines on the `Map`'s insertion order). Reopen when such a document exists.
  *Fixed 404b7f9, 2026-09-27 (`archive/plans/mermaid-pipeline.md`): the cache keeps the 200 most
  recently used instead of clearing wholesale past the limit — a `Map` in least-recently-used
  order, a document's own drawings always moved to the newest end before the oldest elsewhere
  are evicted. Verified: 205 stale entries plus a one-diagram document trims to exactly 200,
  keeping the newest; a fully cached document revisited is marked used again; a document with
  more diagrams than the limit keeps every one of them while the oldest elsewhere are dropped.*
- [x] **The overlay's id rewrite can change a label's text** (added 2026-09-26, review loop).
  `openDiagram` rewrites the diagram's own id in the SVG string, so a label whose text contains
  `#Mermaid-N` or `"Mermaid-N` for that diagram's id reads differently in the overlay (the
  page copy is untouched). Fix: rewrite ids on the parsed SVG (attributes and its `<style>`)
  rather than the string; the unnamespaced-ids item above wants the same routine. Reopen with
  that item, or when a real label hits it.
  *Fixed d730f11, 2026-09-27 (`archive/plans/mermaid-pipeline.md`): the overlay now parses its
  copy into an SVG element and reuses `renameIds` — the routine the unnamespaced-ids fix above
  added — instead of a string `replaceAll`, renaming every id under a `-zoom` suffix and
  rewriting every reference along with it. Verified: a label naming the diagram's own id reads
  the same in the overlay as on the page, every id in the copy starts with the `-zoom` root, and
  arrowheads still resolve.*
- [x] **The foreignObject check runs after mermaid's temporary in-page render** (added
  2026-09-26, review loop). `mermaid.render` draws into a temporary element in the document
  before handing back the SVG string the backstop checks, so a drawing that is then refused
  had its filtered markup live for that moment. It matters only for an HTML-label route not
  yet known: the known ones are closed (math refused, HTML labels off) or accepted (event
  modeling). Fix: render in an isolated document, such as a sandboxed iframe. Reopen when a
  new HTML-label route is found, or on a mermaid major bump.
  *Fixed 7a63106, 2026-09-27 (`archive/plans/mermaid-pipeline.md`): mermaid now renders inside a
  sandboxed, origin-less `iframe` (`sandbox="allow-scripts"`, reached over `postMessage` through
  the new `src/diagram-frame.js`) rather than in a temporary element of the app's own document,
  so a drawing later refused — by this backstop, or the style check above — was never live in
  the page. Verified: `window.mermaid` is `undefined`, no `script[src*="mermaid"]` in the page,
  the frame's `contentDocument` is `null`, and a `MutationObserver` on the document sees no
  mutation while a diagram renders. A renderer that fails to load leaves blocks as code within
  about a second (or ~1.2 s for the bridge script specifically) and is rebuilt for the next
  document. Cost: about +15 ms on a window's first diagram document, not the ~200 ms estimated;
  later opens with new diagrams measured 13–18% faster than before the frame, since it has no
  app stylesheet to recalculate against.*
- [x] **The diagram overlay duplicates the image viewer's zoom and pan** (added 2026-09-26,
  third review). About 70 lines of `openDiagram`/`zoomDiagram`/`onDiagram*` mirrored
  `zoomTo`/`onImage*`, differing in the element and the state object, so a fix to one could
  miss the other.
  *Fixed 1658765, 2026-09-28 (`archive/plans/viewer-follow-ups.md`): both share one core now,
  `zoomAbout` and `dragPan`, parameterised on the view, the element and the state; wheel,
  double-click, toolbar and keys stay per viewer. Before/after measurements matched 290 of 290.*
- [x] **`docTarget`'s lookup order can differ from GitHub's** (added 2026-09-26, third
  review). It tried `user-content-<name>` across the whole page, then the bare name, then the
  name without its prefix, only those two inside the document, so `#user-content-x` could land
  on the wrong heading and a
  footnote link could land on a heading of the same name.
  *Fixed b5bb12b, 2026-09-28 (`archive/plans/viewer-follow-ups.md`): a name already carrying
  `user-content-` is looked up as written first, GitHub's own order, and a `fn-`/`fnref-` name
  tries the bare footnote in the document first.*
- [x] **Link clicks on a page are dropped while its refresh draws diagrams** (added
  2026-09-26, review loop). `onLinkClick` ignored every link click while
  `shownToken !== renderToken`, so during a save or a switch in flight the links on the page
  on screen went dead.
  *Fixed de4aebb, 2026-09-28 (`archive/plans/viewer-follow-ups.md`): a click now acts on the
  page on screen, and one that navigates outdates the pending render; a switch to another tab
  or document still leaves its links dead, as before.*
- [x] **A diagram or a picture opens only with a mouse** (added 2026-09-26, review of the
  Mermaid work). Neither `.mermaid-diagram` nor `img[data-file]` was focusable, so neither
  could be reached or opened from the keyboard.
  *Fixed 1b655d5, 2026-09-28 (`archive/plans/viewer-follow-ups.md`): both take `tabindex="0"`
  and a visible focus ring, and Enter or Space open them as a click would; closing the overlay
  or a save returns focus to the same one. Keeping focus on a link inside a diagram across a
  light/dark redraw, and keyboard access to sequence actor menus, stay open — see
  `docs/open-items.md`.*
- [x] **A document with images comes back lower than it was left** (added 2026-10-07). A
  restore or Back sets the saved scroll one frame after render (`app.js:1413-1426`) without
  waiting for images, so an image above that spot that loads afterwards pushes the text down by
  its height. Measured: on Windows, README saved at 800 came back at about 1422 (the top
  screenshot's height), on the installed 1.7.1 (same Tauri as 1.7.2) and on tauri 2.12.1; on
  Linux, Back to README landed at 14079 for 15819. The Mac showed no drift (the image likely
  loaded first; reasoned). Likely fix:
  re-apply the saved scroll once images above it have loaded, or wait for them first; walk on
  all three, since timing differs per webview. Reopen with the session-restore plan, the next
  one now that the CLI 2.12.1 plan is done (with the next two items and *On GNOME, a restored
  window grows*).
  *Fixed 2026-10-08, 91a3a9b (`archive/plans/session-restore.md` Task 1): a restored or Back
  position is held while the page grows, re-applied at every height change (a ResizeObserver, again
  a frame later, and a 100 ms timer, since WebKitGTK on Wayland holds every rendering update for
  about 2 s while large images decode), and let go at the reader's own scroll (a wheel, a scroll
  key, a touch, a scrollbar press, or a move with the height unchanged), once every image has
  settled, or after 60 s. Walked: on Windows the drift is gone (README 1500 → 2297, +797 px, in the
  plan's scroll probe P3; README and Back exact; reader input during the load kept in every trial);
  on Linux Wayland the saved position is back within 52 ms of the page reaching its full height; the
  Mac exact.*
- [x] **On Windows, the last-used window doesn't come back in front** (added 2026-10-07). Two
  windows, the normal one used last, the other (`main`) maximized: after a restore `main` was
  in front, on the installed 1.7.1 and on 2.12.1. The Mac and Linux put the last-used one in
  front. Not investigated; a guess is that maximizing `main` after it shows also activates it,
  so it only happens with a maximized first window (untested — the first step is that probe).
  Reopen with the session-restore plan.
  *Fixed 2026-10-08, f68844c and b0b1d7f (`archive/plans/session-restore.md` Tasks 2 and 2b): the
  plan's first probe found the saved order itself wrong: closing the back window first saved it as
  the most recent, so it came back in front. Closed windows are now written by a focus-order
  snapshot taken at the first close request, and every restored window hands the front to the
  last-used one through `behind`. Walked: a real × front first and a scripted close back first (all
  three), the taskbar thumbnail's × and *Close all windows* (Windows), Cmd+Q and the red button on a
  background window (Mac), *Reopen* and a file opened while restoring (all three).*
- [x] **On GNOME, a restored window grows each launch** (added 2026-10-07, measured on Ubuntu
  26.04's GNOME Wayland). A normal window came back 52×89 px bigger each time (1100×860 →
  1152×949 → 1204×1038; 1.7.2: +52×99). `Frame::of` saves `inner_size()`, which there includes
  the GTK title bar and shadow, and `apply()` sets it back as the content size
  (`session.rs:106-128`). Windows and the Mac came back at exactly their size. Not measured:
  GNOME on X11, KDE, others. Likely fix: measure the decoration difference at runtime and save a
  size that round-trips. Reopen with the session-restore plan.
  *Fixed 2026-10-08, a5f4e35 (`archive/plans/session-restore.md` Task 4): on Linux the saved size is
  GTK's (`gtk_window_get_size`, read on the main thread), the counterpart of the resize that sets it
  back. Walked on the VM: 1100×860 through three cycles on Wayland (was +52×89 each); X11
  unchanged.*
- [x] **On macOS Shift+Cmd+W closes a tab, not the window** (added 2026-09-28, the drive-app
  macOS run, measured). The webview sees a real key before the menu, and `onKeydown` handled `w`
  with any Shift as close-tab, so **Window › Close Window** never fired from the keyboard.
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, ruling Q6): on the Mac the page leaves
  Shift+Cmd+W to the menu, and README's workaround sentence is gone. Walked on the Mac with a
  real key: a two-tab window closed whole, the other window kept its tabs.*
- [x] **On Linux, Ctrl+Shift+Tab doesn't go to the previous tab** (added 2026-10-07, seen with
  xdotool under Xvfb only). WebKitGTK names the key `Unidentified` (it is `ISO_Left_Tab`), and
  `onKeydown` matched `event.key === "Tab"` only.
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, change review): the Tab shortcuts also
  match `keyCode` 9, as does the Open menu's Tab. Walked on Linux: back one tab at a time and a
  wrap from the first to the last; Shift+Tab in a filter still moves focus.*
- [x] **Ctrl/Cmd+Shift+T reopens a tab at the end of the strip** (added 2026-10-07, seen on the
  Mac; the code is shared). The closed-tab record kept no position.
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, ruling Q7): a closed tab keeps its index
  and comes back there, or at the end if the strip has since shrunk. Walked on all three.*
- [x] **On macOS and Linux, some app text speaks Windows** (added 2026-10-07, the Mac's W12).
  The Open-mode hint said Explorer, and tooltips said Ctrl and Alt, on every platform.
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, rulings Q5 and Q9): the hint says Finder on
  the Mac and "your file manager" on Linux; on the Mac every tooltip, key hint and menu key reads
  ⌘, ⇧ and ⌥ (⌘O, ⇧⌘O, ⌥←, ⇧Enter, ⌘-Click, ⇧-Click). Walked on the Mac: a scan of the page
  found no Windows key name left.*
- [x] **On macOS, Option+Left/Right in the tree filter and the find bar goes Back/Forward, not a
  word** (added 2026-10-09, `archive/plans/find-in-document.md`, ruling G).
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, rulings Q7 and G): on the Mac, in any text
  box, the keys are left to the box. Walked on the Mac: the caret moves by a word in the tree
  filter, the find bar, the tab switcher and Settings' font box; in the page they still go
  Back/Forward.*
- [x] **On Linux, a tab in an overflowing strip takes clicks only in its top 7 px** (added
  2026-10-17, the tab switcher walks). Below that a click hit `#tabs`, and a drag scrolled the
  strip.
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, ruling Q1): the probe found WebKitGTK's
  overlay scrollbar taking a fixed 21 px band at the strip's foot; on Linux the strip goes
  without a scrollbar (the wheel, Shift+wheel and the active tab's reveal move it). Walked on
  Wayland and X11: clicks and drags work over the whole tab.*
- [x] **The tab strip doesn't scroll to the active tab, and a plain wheel doesn't scroll it**
  (added 2026-10-17, the tab switcher walks).
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, rulings Q2, Q4, Q8 and A-D): when the
  active tab or its document changes, the strip scrolls the least amount that shows it whole; a
  live reload or a hand scroll is left alone. A plain wheel over a strip with a tab cut off
  scrolls it sideways, and a scroll hold lets it. Walked on all three, restore at launch
  included.*
- [x] **On macOS, the app's Ctrl shortcuts also fire on the Control key** (added 2026-10-17, the
  tab switcher walks).
  *Fixed 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, rulings Q3 and E): on the Mac every
  shortcut is Cmd-only, but for Control+Tab, and zoom by Control+wheel or a pinch. Keys holding
  Control and Cmd together go to the system, so Control+Cmd+F is full screen. Walked on the Mac
  with real keys: Control+letters reach text boxes, and every Cmd shortcut works.*
- [x] **On Wayland, the tab switcher's list rendered heavier in a light theme** (added
  2026-10-17, the tab switcher walks, Linux VM).
  *Fixed 2026-10-19 (`archive/plans/heavy-text-on-linux.md`): on Linux an overflowing scroller
  is composited, and WebKitGTK's subpixel text in it came out ~43% heavier in a light theme
  (thinner in a dark one). The tab strip and the sidebar tree had it too (scope probe); the
  switcher's input and code blocks didn't. On Linux the three now use grayscale smoothing, which
  gives each its short-list weight. Walked on Wayland, Xvfb, XWayland and a local AppImage
  (host WebKitGTK 2.52.6; the shipped one's 2.50.4 unmeasured); Windows and the Mac unchanged.*
- [x] **A restored reading position can land a screen past its spot after a page reload**
  (added 2026-10-18, the tab-strip walks, Windows).
  *Fixed 2026-10-19 (`archive/plans/restore-banks-its-spot.md`): not an overshoot. A scroll
  event during the restore banked a passing spot, the hold's last `scrollTo` fired none to
  correct it, and a quit saved it: 7 of 20 launches and 9 of 30 reloads of `slow.md` off at
  v1.8.6 on Windows. The hold now banks the live spot and schedules a report as it lets go
  (the report kept by the owner as cover for slow holds, though Windows and Wayland didn't need
  it). Walked: Windows 0 of 20 off, plus the kill, find-jump and switch-away paths; the Mac and
  Linux (X11, Wayland) never reproduced it, at v1.8.6 or the fix, 0 of 80. Seen once only, on
  909faa9: a hold let go early on a 2 px move at 236 ms and the page landed at 16015; never on
  v1.8.6 or the fix in ~180 runs. Left: a page left or reloaded mid-restore (`open-items.md`).*
- [x] **A short tab drag moves the tab one slot fewer than its distance** (added 2026-10-18, the
  tab-strip walks, Linux).
  *Fixed 2026-10-19 (`archive/plans/tab-drag-half-pitch.md`): the tab swapped only when the
  pointer passed the next tab's middle, a full pitch, shifted 9 px by the label-middle grab, on
  all three. Now it swaps once its leading edge passes the neighbour's middle: at 80 px tabs 42,
  124 and 206 px, so 85/170/255 move 1/2/3, both ways and wherever it's grabbed. Walked on all
  three; cross-window drops unchanged.*
- [x] **A page left or re-rendered while its position restores can bank a passing spot** (added
  2026-10-19, `archive/plans/restore-banks-its-spot.md`, triage 2-4).
  *Fixed 2026-10-19 (`archive/plans/restore-banks-its-target.md`): while a restore's hold runs
  for the entry on screen, `rememberScroll` banks the hold's target, not the spot anchoring is
  passing through; a reader's scroll ends the hold first, so it still banks its own spot.
  Walked: Windows, a live reload mid-restore 10 of 10 at 20000 (v1.8.7: 2 of 3 low), a switch
  away mid-restore 10 of 10 (78 logged banks, all 20000, while the page passed 938-29045); Linux
  Wayland 0 of 30 reports off, launches, reloads and switches onto a restoring tab alike, so
  the plan's Q1 gap didn't show; the Mac unchanged. One Linux walk launch lost its WebDriver
  session (1 of 31, no crash report, cause unknown): noted only, an item if it recurs. Left: the
  few-millisecond 0 after a swap (`open-items.md`, accepted).*
- [x] **On Linux X11, a long or image-heavy document can freeze the page** (added 2026-10-08, the
  session-restore walks on the Linux VM).
  *Fixed 2026-10-20 (`archive/plans/xwayland-freeze.md`): any document, not only long ones. The
  probe found the shipped v1.8.7 AppImage (bundled WebKitGTK 2.50.4, forced to X11, so under
  XWayland on a Wayland desktop) frozen after its first paint in 26 of 26 driver-less launches;
  `WEBKIT_DISABLE_DMABUF_RENDERER=1` avoided it 26 of 26, at ~1.6x the web process's CPU while
  scrolling (45% → 72%; ~+7 points with 2.52.6), memory unchanged. The app now sets it at startup
  when it will run X11 on a Wayland desktop, unless the user set it. Walked on the Linux VM: a
  locally built AppImage (2.52.6) 0 of 26 frozen; a user's `0` wins (6 of 6 frozen); native
  Wayland and `wayland,x11` left alone, `x11` and `x11,wayland` set. Unmeasured: the shipped
  AppImage with the fix (after release), real hardware, KDE. Left: native Xorg and a launch
  without Wayland markers (`open-items.md`, accepted); a launch failing with no crash report
  (`open-items.md`, deferred). The README stays as is (owner, triage 3).*
- [x] **A diagram's links and actor menus lack full keyboard access** (added 2026-09-26,
  review of the Mermaid work; narrowed 2026-09-28, `archive/plans/viewer-follow-ups.md`). A
  diagram or picture is now focusable and opens with Enter or Space (Task 4). What's left:
  keyboard focus on a link inside a diagram is lost when a light/dark change redraws it, since
  `redrawDiagrams` replaces the SVG — fix: note the focused link's index among the figure's
  links before the swap, focus the same one after. And a sequence diagram's actor menus are
  mouse-only, with no keyboard way to open or step through them, and a redraw closes an open
  one. A keyboard-focused diagram that fails to draw in the new look is replaced by its code
  block, so focus is lost. Reopen with the next accessibility pass, or when someone asks.
  *Fixed 2026-10-25 (`archive/plans/real-deferred-items.md`, Part B): a focused link keeps its
  place across a light/dark redraw; a failed redraw puts focus on its reason, which now starts
  "Diagram didn't draw:"; each actor with a menu is a button that Enter or Space opens, Tab
  steps through its links and Escape returns. Screen readers say each actor once, left to right,
  and name an open menu "<actor>'s links" (Narrator and VoiceOver; Orca's limits are under
  Accepted limits). Walked on Windows, macOS and Linux.*
- [x] **A macOS tab tear-off lands 32 pt high** (added 2026-09-28, the drive-app
  macOS run, `archive/plans/drive-app-macos.md`). On macOS `invoke("window_origin")` was measured
  to return the top of the window frame, not of the content: 32 pt higher, the title bar. The
  tear-off maps the cursor with it (`screenPoint` in `app.js`, then `drop_tab`'s
  `Placement::Cursor`), so the new window should land that much high. Cause unknown: tao
  0.35.3's `inner_position` reads as the content rect. Reopen when a macOS tear-off is seen
  landing high, or when `window_origin` is touched.
  *Seen 2026-10-07 on macOS 26.7.1, tauri 2.12.1 / tao 0.37.1 (`archive/plans/tauri-2.12.md`,
  walk W2): a real drag released at 200,140 pt opened the window's frame at 60,84 — 140 pt left and
  56 pt up of the cursor, 32 pt higher than the 140,24 the code intends (`drop_tab`,
  `main.rs:1170`). On Windows and Linux the same drop lands at exactly 140,24. That trigger
  fired; kept deferred by the owner 2026-10-07, now with the trigger *the tear-off placement
  work* (with *A torn-off window can land off-screen* and *A tab released level with the strip
  but outside the window reorders it*).*
  *Fixed 2026-10-25 (`archive/plans/real-deferred-items.md`, Part A): on macOS `window_origin`
  also reports the frame's height, and `screenPoint` takes the title bar off; a macOS drop now
  lands at 140,24 like the others. Walked on the Mac.*
- [x] **A torn-off window can land off-screen** (added 2026-10-07). On Windows and Linux a
  tab dropped away from every window opens one 140,24 px up-left of the cursor at full size,
  with no clamp (`drop_tab`, `main.rs:1170`): a drop at y=1100 on a 1440-high screen put the
  bottom at 1975 (measured, Windows). The title bar stays on screen then; a drop within 24 px of
  the top would put it above the screen (reasoned, untested). macOS clamps it itself. Likely
  fix: clamp to the work area of the monitor under the cursor, as `Frame::apply` checks
  monitors. Reopen with the tear-off placement work (with the macOS 32 pt item above and the
  next one), or on a report of a window landing off-screen.
  *Fixed 2026-10-25 (`archive/plans/real-deferred-items.md`, Part A): the window is clamped to
  the work area of the monitor under the drop, at the size it will have there (scaled to that
  monitor, frame included, shrunk to fit if too big), and on Linux moved again once shown, since
  GNOME places a new window on the main monitor. Walked on one monitor on all three, and across
  100/150 % (Windows) and 100/200 % (Linux) monitors. Leftovers are under Deferred and Accepted
  limits.*
- [x] **A tab released level with the strip but outside the window reorders it** (added
  2026-10-07, seen on the Mac; the code is shared). `inStrip` (`app.js:3378`) tests the
  pointer's height only, so a release at the strip's height far to the side reorders the tab to
  the end instead of tearing it off. Whether that was meant as a forgiving reorder is unknown.
  Likely fix: also require the pointer within the window's width plus slack. Reopen with the
  tear-off placement work.
  *Fixed 2026-10-25 (`archive/plans/real-deferred-items.md`, Part A): `inStrip` also wants the
  pointer within the window's width plus the strip's slack, so a release beside the window tears
  off. Walked on all three.*
- [x] **In a narrow window a wide diagram shrinks until its labels can't be read** (added
  2026-10-11, the reading-width walks, `archive/plans/reading-width.md`). At ~700 px a 10-node `LR`
  flowchart (natural ~2 240 px) is scaled to the ~610 px column on all three engines, and it
  doesn't scroll in its box. It did the same before the reading width: mermaid's `width="100%"`
  shrank it too. The zoom view shows it full size. A fix to start from: a smallest readable
  scale, past which the drawing keeps that width and scrolls in its box. Reopen on a report of
  unreadable diagrams in a narrow window, or with the next diagram layout work.
  *Fixed 2026-10-25 (`archive/plans/real-deferred-items.md`, Part C): a diagram shrinks to at
  most 0.6 of its size, past which it keeps that width and scrolls sideways in its box; the zoom
  view still fits it whole. Walked at 700 px on all three.*
- [x] **F5 doesn't retry a timed-out diagram** (added 2026-09-28, final review of
  `archive/plans/mermaid-follow-ups.md`). "Diagram didn't draw: It took too long." is cached, and
  survives F5, reopening and an unchanged save; only a restart, a theme or font change, or LRU
  eviction clears it. Measured 2026-09-28: minimised WebView2 doesn't throttle (rAF kept
  running, the 30 s timer fired at 30,002 ms, diagrams drew while minimised), so minimising
  alone won't cause one. On Windows the frame shares the page's process, so a render that
  finishes past 30 s may race the timer and cache the message anyway. Fix: have `refresh()`
  evict timeout entries for the active document. Reopen when someone hits a timed-out diagram
  they expected F5 to retry.
  *Fixed 2026-10-30 (`archive/plans/deps-and-three-fixes.md`, a5bb89c): before it shows a document,
  `refresh()` drops every cached "It took too long." for that document's diagrams, so F5
  draws them again. Walked on all three: with a timeout cached, F5 showed the message and
  the next F5 drew the diagram.*
- [x] **A renderer that fails to load is tried again for every document** (added 2026-09-28,
  the Linux run). A load failure is not cached, so while the frame cannot load, each document
  with a diagram waits out `loadRenderer`'s 15 s before showing its blocks as code. Fix: keep
  the failure for the window, cleared when a theme or font change redraws. Reopen when the
  frame is found failing to load anywhere in real use.
  *Fixed 2026-10-30 (`archive/plans/deps-and-three-fixes.md`, 98c31d0): the failure is kept for the
  window, so the next document with a diagram shows its blocks as code at once; a theme or
  font redraw clears it and tries again. Walked on Windows: no new frame for the second
  document, and a look change recovered.*
- [x] **Closing the dragged tab mid-drag may leave another window's drop caret lit** (added
  2026-10-20, the tab drag plan's review, `archive/plans/tab-drag-half-pitch.md`). Reasoned from
  the code, never seen. Ctrl+W during a drag closes the active tab; if that leaves one tab, the
  strip hides and the drag counts as detached. Released still detached, `onDragEnd` finds no tab
  (`app.js:4508-4509`) and returns without `drag_cancel`, so on Windows (`crossWindowDrag`) a
  caret another window lit from earlier `drag_over` probes may stay lit. Likely fix: send
  `drag_cancel` on that early return. Reopen on a report of a drop caret left showing.
  *Fixed 2026-10-30 (`archive/plans/deps-and-three-fixes.md`, 705149a): `onDragEnd` sends
  `drag_cancel` when the dragged tab is gone. Walked on Windows, which also showed the item
  was reachable: Ctrl+W does close the dragged tab mid-drag, and the caret stayed lit
  before the fix and cleared after.*
- [x] **On macOS, a pinch zooms a document in steps, not smoothly** (added 2026-11-13,
  `archive/plans/document-zoom.md`, the walk). A pinch walks the same 13 levels as the keys,
  one per 20 px of the pinch's wheel, each a full re-layout: 16 pinches by the owner's hand
  moved 3 to 6 levels each (100% to 150%, 110% to 300%), about one step fewer than the
  fingers asked for, and the owner found it "chunky or not smooth". Shipped as built by the
  owner's ruling, with a smooth pinch to follow the release. A way to start from: scale the
  page with the fingers during the pinch (a transform, no re-layout) and settle on a level
  when it ends. Unmeasured: blur or stutter on a large document, and the snap at the end
  unless a level off the ladder may be saved. The place-keeping of a wheel step
  (`zoomAnchor`) is replaced on that path, and with it the creep on empty space (*Accepted
  limits*). Reopen as the next change after the document-zoom release.
  *Fixed 2026-11-17 (`archive/plans/smooth-pinch-macos.md`): a pinch follows the fingers and
  stops on any whole percent from 50 to 300, saved once, with one toast. A document of up to
  2 600 elements, about three READMEs, gets the real zoom on every frame, so nothing changes
  when the fingers lift; a larger one is scaled as a picture and laid out once at the end.
  Walked on the owner's Mac, whose hand called the README "Smooth, nothing changes" and set
  that limit. What is left is in `open-items.md`, under *Accepted limits* and *Deferred*.*
- [x] **A tab not on screen loses its place after a change of zoom** (added 2026-11-13,
  `archive/plans/document-zoom.md`, triage, as an accepted limit; deferred 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, triage). A document that isn't shown isn't laid out,
  so its saved offset is multiplied by the ratio of the two levels, and what does not scale
  with the level moves under it. Recorded at first as 32 to 35 px in the walk and 16 to
  254 px in the trials. Measured on the README in 2026-11: 449 to 450 px after a pinch or a
  step from 100% to 165%, and 966 px after 100% to 150% with the keys' three steps or a
  pinch alike; a tab switched to in the middle of a change landed 219 to 448 px off. The
  README's blocks that keep their size (a blocked badge picture, what the pane limits) add up
  over a long page. A way to start from: remember the line at the top of the view, as a step
  holds one on screen, not a number of px. Needs a plan of its own. Reopen at the next change
  to the document zoom or to how a tab keeps its place.
  *Fixed 2026-11-17 (`archive/plans/hidden-tab-place.md`): a page that leaves the screen
  banks what is at the top of its view (the node, by its path from the document, and the
  top of its line), and after a change of level is put back by that, as a zoom step holds a
  line on screen. With the level unchanged it comes back by its offset as before. Walked on
  all three platforms against 1.9.3, twenty places on the README and four changes of level:
  within 0.5 px on Windows, 1.0 px on macOS and 0.98 px on Linux, where 1.9.3 was up to
  45 443, 44 401 and 43 332 px off; a closed tab reopened, a picture in the same tab, Back,
  and pictures still loading above the place the same. What is left is in `open-items.md`,
  under *Accepted limits*.*
- [x] **`comrak` comes with features the app does not use** (added 2026-11-30,
  `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). `src-tauri/Cargo.toml` takes
  `comrak` with its default features (`cli`, `syntect-onig`, `bon`). `cli` is its command line
  tool and brings in `clap`, `shell-words`, `xdg` and `fmt2io`, and turns on shortcodes
  (`emojis`), `phoenix_heex`, attributes and, new in 1.2, grid tables, which is what brought
  `unicode-width` into the lockfile with this bump (read from `comrak-1.2.0/Cargo.toml`). The
  app calls none of it (reasoned: `render.rs` uses the parser, the HTML writer and the heading
  adapter only). `default-features = false` is untried: whether it builds, and what it does to
  the crate count and the size of the binary, are not measured. Reopen at the next comrak bump
  or the next dependency clean-up.
  *Closed 2026-11-30: `comrak` is taken with `default-features = false` (`1d4d28d`,
  `archive/plans/comrak-features-and-licence-list.md`). 29 packages left the lockfile, and 30
  crates left the Windows build (342 to 312), 28 the Linux one and 29 the macOS one. The 88
  tracked Markdown files render byte for byte the same before and after (measured), and the exe
  of a plain release build is 610,304 bytes (7.7%) smaller.*
- [x] **The licence list's counts are off** (added 2026-11-30,
  `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). `src-tauri/THIRD-PARTY-LICENSES.md`
  says 349 crates reach the Windows release build. Counted the way its own "Regenerating"
  section says, `main` had 339 before the comrak 1.2 bump and has 342 after it: four in under
  `MIT OR Apache-2.0` (`unicode-width` 0.2.3, `hybrid-array` 0.4.15, `const-oid` 0.10.3, and
  `windows-sys` 0.52.0 beside the 0.61 the build already has), one out under `MIT`
  (`generic-array` 0.14.7). No licence the list does not already have came in (measured), so
  what it asks of the app is unchanged. Which per-licence rows are off, and by how much, is not
  checked: that is the re-audit. Reopen together with the `comrak` features entry above, which
  takes crates out of the list (`fmt2io` is the only one under `MITNFA`), or before the next
  release, whichever comes first.
  *Closed 2026-11-30: recounted once the `comrak` features were gone (`1d4d28d`): 312 crates,
  the `MIT OR Apache-2.0` row 195, `MIT` 67, `Unicode-3.0` 20, the `MITNFA` row gone, the ten
  other rows as they were. Before the change two rows and the total were off: the file said 227,
  70 and 349 where `main` had 218, 72 and 342. The file's "Regenerating" section now says how a
  licence string is put in a row, and the release skill asks for a recount when a crate comes or
  goes (`e8cd956`).*
- [x] **`notify` 9 is held back** (added 2026-11-30,
  `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). Dependabot offers `notify` 8.2.2 to
  9.0.0 (pull request #29), a rewrite of every backend; it was left out of the comrak and tauri bump
  and gets a plan of its own. Known: on macOS 9.0.0 refuses a watch once the process watches more
  folders than its open-file limit divided by twelve, counted across every watcher (read:
  `notify-9.0.0/src/fsevent.rs:981-987`, `:588-603`), and `watch.rs` ignores that error, so the
  folder would go unwatched without a word. Compiled against 9.0.0, `watch.rs` builds and lints
  clean on Windows as it is. Not measured: the limit inside the app on the owner's Mac, and how many
  folders the app watches in ordinary use. Reopen when Dependabot's pull request for it is next
  taken up; that measurement on the Mac is the first step.
  *Closed 2026-11-30 (`archive/plans/notify-9.md`): taken as `a27f64d`, with the app raising its own
  open-file limit on macOS at start. The measurement asked for: started at 256, the app's limit read
  2,560 on macOS 26.7.1 without that raise and 12,544 with it, and 41 folders were watched under
  9.0.0 either way. Walked on all three platforms, seven steps each. What was put off or accepted is
  in `open-items.md` and under* Accepted limits *below.*
- [x] **Settings' *Check now* may sit out of reach below the dialog** (added 2026-10-08, the 1.7.3 →
  1.7.4 update walk on the Windows VM, 1920×1200). With the update dialog showing, the VM opened
  Settings › *Check now*, but the button sat below the bottom edge of the Settings dialog and a
  click there registered nothing (an empty status line); the offer came from the startup check
  instead. Seen once, with 1.7.3. Not known: whether the Settings content scrolls there, whether the
  update dialog on top hid it, or whether a default-size window shows it fine. The Mac's *Check now*
  worked. First step: reproduce on the Windows VM with and without the update dialog open, at the
  window's default size. Reopen with the next UI work, or on a report.
  *Closed 2026-11-30: not reproduced on `26ce435` (1.9.4), on the Windows VM. The Settings dialog
  was rebuilt in 1.8.3 (`2959bf7`): *Updates* is its first section, and the dialog scrolls inside.
  At the first-launch size (1100×860) the button is inside the dialog and a real click works. With
  the update dialog showing, Settings cannot be opened at all; with it opened over Settings, a click
  is blocked until it closes and works after. At the smallest window height the button starts out
  under the pinned *Done* row: accepted, under* Accepted limits *below.*
- [x] **The Windows `drive-app` notes carry no "Proven on" stamp** (added 2026-11-28, the prompt
  audit's full read). `linux.md` and `macos.md` each open with the OS and app version their
  measured facts were taken on; `.claude/skills/drive-app/SKILL.md`, the Windows file, has none,
  so nothing tells a reader when its measured gotchas need re-checking. The Windows and WebView2
  versions those facts were measured on are not recorded, so the stamp cannot be added from
  memory. Reopen at the next Windows walk: add the stamp with that run's Windows, WebView2 and
  app versions.
  *Closed 2026-11-30: stamped from that day's walks on the Windows VM: Windows 11 Pro 26H2
  (10.0.26300.9974), WebView2 158.0.4370.45, app 1.9.4. The line says "Last walked", not "Proven
  on": those walks did not measure every gotcha in the file again, and did not run the native
  dialogs.*
- [x] **drive-app: that a reload clears page instrumentation is unmeasured** (added 2026-11-28,
  the prompt audit's walk). `.claude/skills/drive-app/SKILL.md`, under *Instrumentation piles
  up*, says `location.reload()` clears the listeners and wrappers earlier `eval`s installed, and
  brings the window's tabs back. The tabs half is the skill's own measured note. The clearing
  half is reasoned from how a page reload works; it was not run in the app. Reopen at the next
  Windows walk: install a listener, reload, and check it is gone.
  *Closed 2026-11-30: measured on the Windows VM (Windows 11 Pro 26H2, WebView2 158.0.4370.45, 1.9.4
  at `26ce435`). After `location.reload()` a variable set on `window` was gone, a `keydown` listener
  no longer fired, a wrapped `console.error` was native again, and the tab came back. The skill's
  note holds.*
- [x] **`drive-app/SKILL.md` is close to the size that survives a compaction** (added
  2026-11-28, the prompt audit's walk). The file is 19,843 characters. After a compaction Claude
  Code re-attaches about the first 5,000 tokens of an invoked skill, about 20,000 characters (the
  owner's check of the Claude Code skills docs, 2026-11-28). The file's token count is not
  measured, and text this dense with code can hold more tokens than that estimate allows. The
  rules that must survive (the VM rule, the settings backups, the `sendkeys.ps1` and NSIS rules)
  end within its first 14,500 characters; a cut would drop the last page-level gotchas. Reopen
  at the next edit that adds text to the file: count its tokens, or move *Other gotchas* into a
  reference file with a contents list.
  *Kept open by the owner 2026-11-30: a two-line stamp of the last Windows walk was added, which
  takes the file from 19,843 to 19,988 characters. Its tokens are still not counted. Same trigger.*
  *Closed 2026-12-05: the owner chose the move. The gotchas are in
  `.claude/skills/drive-app/gotchas.md`, which has a contents list; `SKILL.md` is 12,381
  characters and keeps the four rules that must survive. Its tokens are still not counted: at
  that size it is reasoned to fit, not measured.*
- [x] **The description-list size guard may no longer be needed, and its comments describe the
  old comrak** (added 2026-11-30, `archive/plans/comrak-1.2-and-tauri-patches.md`, triage).
  `MAX_DETAILS` in `render.rs` was made to bound a reparse cost in comrak before 1.2. Measured on
  1.2.0 with description lists forced on, in a debug build: 20,000 details in one list took 108
  to 157 ms and 80,000 took 431 to 633 ms, four times the input for four times the time. So what
  the guard was made for is gone. `details()` does not count a line holding only `:` or `~`,
  which 1.2 now reads as a details line, so such lines pass the guard; that costs nothing
  measured. The guard and its comments were left as they are. Three comments describe the old
  comrak: the one above the two limits, and the doc comments of `details` and of the test
  `a_description_list_past_the_limit_reads_as_text`. Apart from that, the comment above the
  limits says "About a third of a second each at the limit", which matches neither version: the
  table at the padding limit took about a sixth of a second in an optimised build, and 5,000
  details 44 ms in a debug build. Also from the change review: the test
  `table_cost_never_undercounts_padding` would not count a padded row that ends in trailing
  whitespace; a weakness of the test, the guard itself was read not to undercount.
  Measured again on 1.3.0 in an optimised build, guard off: 5,000 terms took 6 to 8 ms and 320,000
  took 619 to 644 ms, still in step with size. Ruled 2026-12-15: remove the guard, as a change with
  its own plan, which first times a large list in the window.
  *Closed 2026-12-15: the guard is gone (`eed996d`,
  `archive/plans/remove-description-list-guard.md`). The slowness ended in comrak 0.56, not 1.2:
  20,000 terms took 38 s on 0.55.0 and 0.14 s on 0.56.0, in debug builds. The list was timed in
  headless Edge, not in the window, by the owner's ruling. The weakness of the table test has its own
  entry under* Accepted limits *in `open-items.md`.*

## Needs a Mac, a Dependabot run, or an older build

- [x] **"Update available" in Settings (586560c).** Only the up-to-date path has been seen
  ("You are up to date." on 1.5.9). The other path needs an older build: install 1.5.8 under a
  spare Windows account (it installs per user), then Settings → Check now. Expect "Update…"
  beside the status, and the bar's Update button.
  *Checked on 2026-09-11 with a debug build temporarily reporting 1.5.8, so nothing was
  installed:*
  - *The launch check showed the bar's Update button.*
  - *Settings → Check now said "Version 1.5.9 is available." and showed "Update to 1.5.9…".*
  - *That button closed Settings and opened the update dialog: summary, release-notes link,
    restart warning, Update now. Later closed it.*
  - *Installing was not exercised.*
- [x] **Not driven in the 2026-09-20 smoke pass** (added 2026-09-21). These can be checked
  on this machine with the drive-app skill; the pass did not get to them.
  *All three driven 2026-09-21, `cdp.mjs` having learned `drag` and `key`:*
  - *#12: a, b, c dragged into b, c, a; `session.json` held b, c, a within 1.5 s with nothing
    else touched, and a kill and relaunch brought that order back.*
  - *Tear-off: a tab dragged 250 px down became window `w1` on its own; `main` kept the other
    two in order.*
  - *#16: at 3200 % each arrow press moved the picture 40 px on its own axis. Tab reaches
    `#image-view` (tenth stop). A click pans too, though it does not focus the panel — it
    does with `onImagePointerDown` taken off — since Chromium scrolls the clicked box
    anyway.*
  - *#12, tabs keep the order they were dragged into (0cbadf1):* drag a tab, then read the
    order `session.json` holds. Under `"reopen": "off"` that file has not been there to
    read, so this likely needs `"reopen": "restore"` — back the session up first. The
    skill's cross-window recipe covers the mouse events.
  - *Tab tear-off still works after 0cbadf1's `reportSoon()` in `onDragEnd`.*
  - *#16, arrow keys pan a zoomed picture (a7fc23e):* needs `Input.dispatchKeyEvent`, which
    `cdp.mjs` does not send yet.
- [x] **Dependabot `ci:` prefix (2bace27).** The release-notes filter (`release.yml`, "Build the
  release notes") drops `ci: Bump …`, checked locally; a plain `Bump …` still gets through.
  Confirm the next weekly Dependabot PR is titled `ci: …`.
  *Not yet seen. PR #2 ("Bump softprops/action-gh-release", 2026-09-10) predates 2bace27, so
  it's no evidence either way. The cargo entry's prefix does work: PR #3 (2026-09-12) is titled
  `chore: bump the cargo group …`. Wait for the next github-actions bump.*
  *Proven 2026-09-25: PR #5 (2026-09-24), the first github-actions bump since 2bace27, is
  titled `ci: Bump dtolnay/rust-toolchain …`.*
- [x] **An update restart still restores the session** (added 2026-09-17, 1.6.3). `snapshot`
  claims `session.json` for the restart and sets `AppState.installing`, which stands ordinary
  saves down until the install lands or fails, and the `restart` flag makes the session come
  back whatever **Reopening** says. All of it is verified by reading the code and by the
  `session.rs` tests; none of it has survived a real install, which needs a published release
  to update from. The next in-app update is the proof: tabs, windows and scroll positions
  should all return, even with **Start fresh** selected.
  *Proven 2026-09-25 by the owner's in-app update to 1.6.7 / 1.6.8: tabs, windows and scroll
  positions all came back, through the new restore mark (`040a866`) as well. Under
  **Restore**, not **Start fresh**: the `restart` flag is what overrides the setting, and it is
  the same flag either way.*
- [x] **2026-09-20 review fixes that nothing here could run** (added 2026-09-21). Each passed
  the gates and a code read; none has met the thing it fixes.
  - *#5, a second update refused (769cd54).* The `INSTALLING` guard and its `update-failed`
    broadcast only run during a real install. Only the page's own `installing` flag was
    checked, by eval. The next in-app update proves the ordinary path still installs; the
    refusal itself stays read-only unless Update now is pressed twice on that run.
  - *#6, a file name that is not Unicode (0d08e71).* Needs a Linux file manager handing over
    Latin-1 bytes; Windows cannot pass them and a test cannot inject argv. Proof: on a Linux
    install, open `$'caf\xe9.md'` from the file manager and the app starts.
  - *#27, a theme listed once (0b1c86c).* The test means something only where names ignore
    case. Windows passed locally; the macOS leg first runs it on the next push.
  - *#30 and #31, CI (47e8c0d).* The pinned `checkout` first runs on the next push; the
    pinned upload/download-artifact and the awk `lock=` line on the next release tag. The awk
    line was run once by hand against the real lock file and printed 1.6.5.
  - *#27, #30 and #31 proven 2026-09-21 by 1.6.6: the push's CI run passed on all three legs,
    macOS included; a `workflow_dispatch` packaging build passed before the tag; the v1.6.6
    Release run passed `version`, the checks, all three builds and `publish`. #5 and #6 are
    what keeps this open — 1.6.5 → 1.6.6 is the first in-app update to run #5's guard.*
  - *#5 proven as far as it can be 2026-09-25: the owner's in-app update to 1.6.7 / 1.6.8
    installed and restarted through the guard. The refusal itself stays read-only — nobody
    pressed Update now twice. #6 alone keeps this open.*
  *Retired 2026-09-25: four of five proven. #6 continues as its own item in `open-items.md`,
  "The app starts on a file name that is not Unicode".*
- [x] **The app starts on a file name that is not Unicode** (added 2026-09-25, split from the
  item above; review #6, 0d08e71). `setup` read argv with `std::env::args()`, which panics on
  a non-UTF-8 argument; it now reads `args_os()` lossily. The file itself does not open; that
  is #25, under *Accepted limits*.
  *Proven 2026-09-26 on the .deb from dry run 36186470162, in WSL Ubuntu 24.04 (WSLg): with
  `caf\xe9.md` on disk, both `t4-markdown-viewer <path>` and `gio launch` of the installed
  desktop file (`Exec=… %f`, the path a file manager takes) left the app running with no
  panic. That is the first instance; a *second* instance on such a name aborted in the
  single-instance plugin — a separate bug, under *Bugs*, fixed in 009d8c8.*

- [x] **The rpm has never been installed** (added 2026-09-26, owner kept it open rather than
  accept it). The .deb was checked in WSL Ubuntu on dry run 36186470162: MIME registration,
  `desktop-file-validate`, and a start on a non-Unicode file name. The rpm carries the same
  desktop and MIME files, but nothing has installed it: dependency names, the install
  scriptlets and the MIME cache refresh differ on Fedora. Proof: on a Fedora install (a WSL
  Fedora distro will do), `dnf install` the rpm from a dry run or release, then repeat the
  .deb checks — `xdg-mime query filetype x.jsonc` gives `application/json`, `gio mime
  application/json` lists the app, and `caf\xe9.md` starts it. Reopen sooner on an rpm bug
  report.
  *Proven 2026-09-26 in a throwaway WSL Fedora 44 (since unregistered), on dry run
  36186470162's rpm: `dnf install` resolved its two requires (`libwebkit2gtk-4.1.so.0`,
  `libgtk-3.so.0`) and the post-install scriptlet rebuilt the MIME and desktop caches;
  `desktop-file-validate` passes; `xdg-mime query filetype x.jsonc` gives `application/json`;
  `gio mime` lists the app as default for `application/json` and `text/markdown`; a `.md`
  opens; the app starts on `caf\xe9.md`. It also found the second-instance abort, now under
  *Bugs*.*

- [x] **`.json` / `.jsonc` file registration** (added 2026-09-12, see
  `archive/plans/json-viewer.md`). Only an installed build proves it: on Windows, Explorer's
  *Open with* on a `.json` lists the viewer and the Type column reads "JSON Document" (its own
  ProgID, `T4MarkdownViewer.Json`); on macOS, Finder's *Open With* offers it; on a deb/rpm
  install, `xdg-mime query filetype x.jsonc` gives `application/json` and *Open With* lists the
  app.
  *Windows proven 2026-09-13 on the installed 1.6.0: `HKCU\Software\Classes` has
  `T4MarkdownViewer.Json` ("JSON Document", icon, open command) and both `.json` and `.jsonc`
  list it under `OpenWithProgids`; `.md` still maps to `T4MarkdownViewer.Document`.*
  *deb proven 2026-09-26 on dry run 36186470162's .deb, in WSL Ubuntu 24.04:
  `xdg-mime query filetype x.jsonc` gives `application/json`, `gio mime application/json` and
  `text/markdown` list the app (and default to it), and `desktop-file-validate` passes. rpm
  proven the same way the same day on Fedora 44.*
  *macOS `.json` proven 2026-09-28 on the installed 1.7.1 (macOS 26.7): the bundle's
  `T4MarkdownViewer.Json` type claims `public.json`, LaunchServices lists the app for a
  `.json`, and Finder's *Open With* shows it. `.jsonc` does not bind on macOS — deferred in
  `open-items.md`, owner's call.*

- [x] **Mermaid diagrams on macOS and Linux** (added 2026-09-26, `archive/plans/mermaid-diagrams.md`).
  `drive-app` proves them on Windows (WebView2) only. On a Mac (WKWebView, macOS 13 floor)
  and a deb/rpm install (WebKitGTK), open `examples/kitchen-sink.md`: the diagram draws,
  clicking it opens the overlay, `Ctrl`+wheel (or a trackpad pinch) zooms about the cursor —
  `Cmd`+wheel doesn't, as in a picture tab (`onImageWheel`) and per the README — dragging pans,
  Escape comes back at the same scroll, and the light/dark toggle redraws it, as does an OS
  light/dark switch under a theme that follows the OS. No bundled theme does, so save one in
  the app's themes folder (`src-tauri/themes/README.md` says where) holding
  `:root { color-scheme: light dark } body { background: transparent }`, pick it, and switch
  the OS setting; then again with the body rule replaced by `body { background: #fff }` plus
  `@media (prefers-color-scheme: dark) { body { background: #111 } }`. The page itself must
  change side first — if it doesn't, the webview never saw the switch, which is not this
  check failing.
  *Linux is fully proven, 2026-09-28, on an Ubuntu 26.04 VM (GNOME 50, Wayland, WebKitGTK
  2.52.6), the debug build at e82fe38. Under Xvfb, with real input through xdotool: a click
  opens the overlay; Ctrl+wheel (`xdotool keydown ctrl click 4 keyup ctrl`) zooms about the
  cursor — held sideways at every level, and up and down once the drawing is taller than the
  view (while it is shorter it is centred, so there is nothing to hold it by); a drag of
  (-200, -100) pans exactly that; Escape comes back at the same scroll; the bar's light/dark
  toggle redraws the diagrams both ways. On the live desktop, both test themes changed side
  with the OS and redrew their diagrams at every switch. GNOME has two switches, and the
  webview is dark if either is: Settings' Dark Style (`color-scheme prefer-dark`) or a dark
  GTK theme (`gtk-theme Yaru-dark`, Ubuntu's default, or `Adwaita-dark`). So under a dark GTK
  theme, turning Dark Style off never reaches the app — GNOME's doing, not a failure here.
  macOS still needs a Mac.*
  *Diagrams draw in a sandboxed frame since Task 4 of `archive/plans/mermaid-pipeline.md`
  (2026-09-27), which the check above must also cover: on macOS 13 (WKWebView) and on Linux
  (WebKitGTK), the frame must still load and the diagram still draw, click and zoom as before.
  Windows is proven (`drive-app`, the debug build). Linux is too, since 2026-09-28 (WSL Ubuntu
  24.04, WebKitGTK 2.52.6, the debug build under Xvfb): Task 4 Step 5 (a) drew 35 of 35, (b)
  and (d) passed, and a gantt link, a sequence menu and the keyboard basics worked. Its first run
  drew nothing: wry hands WebKitGTK's subframe navigations to the app's `stay` guard, which
  refused the frame's `about:srcdoc`; `stay` now lets exactly that through (WebView2 never shows
  subframes to it). macOS still needs a Mac. There, per wry #1593, an iframe's navigation
  reaches the new-window handler rather than the navigation handler, so `stay` may never see the
  frame: check the frame loads and the diagrams draw, that nothing opens a window as it does,
  and that a reload (the context menu's Reload) comes back with every tab.*
  *The keyboard work of `archive/plans/viewer-follow-ups.md` (2026-09-28) was measured on
  WebView2 only. On each: Tab to a diagram and to a picture shows the ring; Enter and Space
  open them; a click, Escape, then Space scrolls the page; Escape from a keyboard-opened
  overlay returns focus to the diagram.*
  *macOS run 2026-09-28: macOS 26.7 (arm64), WebKit 21624.5.1.11.3, main at 622f29b,
  `drive-app`'s `macos.md`.
  On a plain debug build, by the owner's eye (the feature build swaps WKWebView's UI delegate,
  which wry #1593 is about): the diagram draws, no second window opens, and the context menu's
  Reload comes back with both tabs and the diagram.
  On the feature build, with real input: 1 block, 1 figure, none left as code, no
  `window.mermaid`; a click opens the overlay; `Ctrl`+wheel and pinch zoom (0.057 to 8.69) —
  sideways the point held to 0.0004 of the width from scale 2 up, and drifted below that (max
  0.16 below scale 1, 0.044 between 1 and 2), where the drawing is centred or the scroll is at
  an edge (reasoned; passed by the owner); up and down it held to 0.025 once the drawing was
  taller than the view; a (-200, -100) drag moved `scrollLeft` exactly 200; Escape came back at
  scroll 2399; the bar's toggle redrew both ways (SVG hash and node fill). Both test themes
  changed side with the OS appearance and redrew at each switch. Keyboard: Tab rings the
  diagram and the picture, Enter and Space open both, Escape from a keyboard-opened overlay
  returns focus to the diagram. The feature build doesn't scroll from the keyboard at all (plain
  builds do, measured), so "a click, Escape, then Space scrolls the page" ran on a plain debug
  build, 2026-09-29: the owner clicked the diagram, Escape closed the overlay, and Space
  scrolled the page (the scroll bar's value 0.8588 → 1.0) without reopening it. macOS proven;
  the item is done.*
  *Closed on macOS 26.7, not the macOS 13 floor the item names: that check is deferred in
  `open-items.md` (2026-09-29, owner's call).*

- [x] **Mac keeps folder access across an update.** 1.5.8 was the first signed build and 1.5.9
  the first signed-to-signed update. CI proves both carry the cert (SHA-1 `53effb03…`). Only a
  Mac updating 1.5.8 → 1.5.9 without a new Documents/Desktop/Downloads prompt proves 929fe3a
  did its job. Any later signed-to-signed step is the same proof: every release since, through
  1.6.8, carries the same certificate.
  *Proven 2026-09-29 on macOS 26.7, the owner at the keys: the signed 1.7.0 in
  `/Applications`, its Documents grant reset (`tccutil reset SystemPolicyDocumentsFolder
  com.montevirgen.t4-markdown-viewer`), listed `~/Documents` in the sidebar on its own
  (Shift+Cmd+O, no Open panel) and macOS asked; the owner allowed it. A relaunch restored the
  sidebar there with no prompt. Then the in-app update to 1.7.1 (same certificate, SHA-1
  `53:EF:FB:03…`, updated in place) relaunched and restored the sidebar on `~/Documents` with
  no prompt: the grant held across the update. Two first attempts proved nothing and were
  redone: one ran an older copy in `~/Applications` whose version was unknown, and opened its
  files through Finder's *Open With* (a file the user opens that way likely skips the Documents
  check; reasoned); in the other, a file picked through the Open panel reopened on restore
  without the Documents check (plausibly the `com.apple.macl` mark the panel leaves;
  reasoned) — so a folder listing is the test, not a file opened by the user.*
- [x] **Cmd+Q loses the last 500 ms of changes** (added 2026-09-25, split from the session
  restore limit; the kill and shutdown half is kept below, under *Accepted limits*). A report
  waits 500 ms for things to settle, and since 21384f3 closing a window waits for it — but the
  predefined Quit (`Item::quit` in `macos_menu`) ends in `applicationWillTerminate`, which `tao`
  turns straight into `RunEvent::Exit` with nothing to hold it.
  *Reproduced 2026-09-28 on macOS 26.7, the debug build at 622f29b (`drive-app`'s `macos.md`),
  with two windows at 1500 and 2400 on disk: the front one scrolled to 3000, then a real Cmd+Q
  through the menu 233 ms later; the app quit, `session.json` still held 2400, and the next
  launch came back at 2400 — the 3000 lost, window order kept. The control, Cmd+Q 1762 ms after
  the scroll, came back at 3000. A first Cmd+Q about 270 ms after a WebDriver call didn't quit
  at all (a second did); cause unknown, ruled noise by the owner.*
  *Fixed 2026-09-29 (ef15e73, `archive/plans/macos-quit-report.md`): report, then exit. The
  app menu's Quit is our own item on Cmd+Q. It asks every booted window to report
  (`quit-requested`), waits up to 1 s for the answers through `session::gather` — the wait the
  update snapshot already used, now shared — and then calls `app.exit(0)`. No window is
  closed on the way out. Checked the same day on macOS 26.7, a debug build of the fix with its
  own `HOME`:*
  - *Q1: the same two windows (README.md behind at 1500, closed-items.md in front at 2400 on
    disk), the front one scrolled to 3000 and a real Cmd+Q 230 ms later. The app exited 337 ms
    after the scroll, and `session.json` held 3000 and 1500, back window first,
    `restart: false`. The next launch, with no file argument, came back at 3000 in front and
    1500 behind. No retry was needed.*
  - *Q2: the app menu shows "Quit T4 Markdown Viewer" with Cmd+Q; clicking it through System
    Events quit the app in about 100 ms.*
  - *Q3: closed-items.md scrolled to 3600 and on disk; then the app brought to the front, which
    made the README.md window key, and Cmd+O opened the Open panel as a sheet on README.md.
    Cmd+Q quit the app in about 100 ms — no crash report, 3600 kept.*
  *A Quit from outside the app (Dock, app switcher), logout and shutdown still go the
  terminate path — see the kill and shutdown limit under *Accepted limits*.*
- [x] **The changes of 2026-09-26 have each run once for real** (moved from `open-items.md`'s
  *First runs after the 2026-09-26 changes*, 2026-10-07).
  - [x] *SHA pinning required* (step 6): the next push to `main` — CI passes on all three legs.
    *CI run 36225138698 on 1e4d190, 2026-09-26: success.*
  - [x] *Dependabot under SHA pinning*: its next weekly run (about 2026-10-02) — the
    "Dependabot Updates" job passes, and any PR it opens passes `checks.yml`.
    *Ticked by the owner 2026-10-07: the Updates runs 36910987673 and 36910984666 passed on
    2026-10-01. The cargo PR they opened, #9, passed CI (36911229040) on Windows and Linux and
    failed on macOS only, at Clippy, on tauri 2.12.0's own test mock (`transparent` missing) —
    not on the pinning. #9 is replaced by `archive/plans/tauri-2.12.md`.*
  - [x] *The approval gate on `signing`*: the 1.6.9 tag — the run waits at the build legs,
    and after approval signs and publishes.
    *Release run 36225335885, 2026-09-26: all three legs `waiting` until approved; then every
    job passed, signed (`F06C…8151`, `53effb03…`, updater `.sig`s) and published v1.6.9.*
  - [x] *The 1.6.8 → 1.6.9 in-app update* (04a3fdc's timeouts and failure message ride in
    1.6.9): an installed 1.6.8 is offered 1.6.9 and installs it.
    *The owner's installed copy updated 2026-09-26: the exe reports 1.6.9 and is signed
    `F06C…8151` (Valid). The timeout and failure message stay unexercised: this update did not
    stall.*
  - [x] *The AppImage and 009d8c8's re-exec*: the next dry run or release — in WSL, a second
    instance of the AppImage on `$'caf\xe9.md'` exits 0 with the first window untouched.
    *The released 1.6.9 AppImage, 2026-09-26, mounted through FUSE in WSL Ubuntu: exit 0, no
    panic, the first window still on `first.md`.*
- [x] **Tauri 2.12.1's crates have each run once for real** (added 2026-10-07,
  `archive/plans/tauri-2.12.md`; moved from `open-items.md`'s *First runs after Tauri 2.12*,
  2026-10-08).
  - [x] *Updater 2.13.1's install path*: the first in-app update **from** a build carrying it —
    the release after the first one with tauri 2.12.1, since an update is installed by the
    outgoing version's updater. The installed copy is offered the new version, installs it and
    restarts into it, on Windows (NSIS) and macOS (the `.app.tar.gz`); the AppImage if walked.
    A failure strands that version's installs, with the manual download as the way out
    (t4-git-ui runs the same updater and accepted the same).
    *The 1.7.3 → 1.7.4 update, 2026-10-08 (release run 37730971929). Windows VM: a fresh 1.7.3
    (Certum-signed installer) was offered 1.7.4 by its startup check, installed it through the
    NSIS `/UPDATE` path with no installer UI seen, and was back as 1.7.4 in 6.5 s with both
    windows, README still maximized, the last-used one in front. Mac: 1.7.3 offered 1.7.4,
    installed the `.app.tar.gz` (the same self-signed cert, `53effb03…`) and restarted on its own
    into 1.7.4 with both windows, the zoomed one still zoomed; no Gatekeeper or folder prompt.
    The AppImage was not walked.*
- [x] **The restart after an update finds no single-instance lock** (added 2026-11-10,
  `archive/plans/cargo-group-bump-pr23.md`, triage; moved from `open-items.md`'s *First runs
  after the single-instance 2.5.5 bump*, 2026-11-14). tauri-plugin-single-instance 2.5.5
  releases its lock in Tauri's `cleanup_before_exit`, no longer in its own `RunEvent::Exit`
  handler. After an update installs, the app restarts itself (`update.rs:197`); a lock still
  held then would make the new process hand over to the dying one and exit, and the app would
  not come back. Read in Tauri 2.12.5 (`app.rs:1449-1455`): the cleanup runs before the
  restart. It can't be walked without a newer release to install. Windows isn't in it: its
  updater exits the process itself (`updater.rs:1050`), and the mutex goes with the process.
  - [x] *macOS*: the first in-app update **from** a build carrying the bump (the release after
    the first one with it, since the outgoing version does the restart). The app comes back by
    itself. Walked 2026-11-13 on macOS 26.7.1, 1.8.11 → 1.9.1 (release run 43397401296): back
    by itself in 3 of 3 runs, 2.5–5.1 s after *Update now*, one new process, the tab restored.
    The lock's release was not observed, only that the new process stayed.
  - [x] *The Linux AppImage*: the same. Walked 2026-11-13 on Ubuntu 26.04.1, 1.8.11 → 1.9.1:
    not proven. The app did not come back in 3 of 3 runs, for another reason, so the new
    process never reached the lock: the restart inherits the AppImage's `LD_LIBRARY_PATH`, and
    the new image's launcher dies in `/usr/bin/env` (`archive/plans/appimage-child-environment.md`).
    *Walked again 2026-11-14 with a build carrying that fix and the bump, made as 1.9.0 (run
    43580778154) and updated to the real 1.9.1: back by itself in 6 of 6 runs under Xvfb
    (5.1–8.1 s), and once by the owner's hand on the GNOME desktop; one process each time, the
    tab restored. Inside an AppImage the restart is now the app's own, which calls the same
    `cleanup_before_exit`. The lock's release was not observed, only that the new process
    stayed.*

## Housekeeping

- [x] **Docs folder layout.** Plans, the review and this tracker all sat in `plans/`.
  *Reorganised 2026-09-13: this file at `docs/`, finished plans in `archive/plans/`, the
  2026-09-12 review in `archive/reviews/`, screenshots unchanged.*
- [x] `archive/plans/ci-alignment.md` and `archive/plans/ci-alignment-round-2.md` still show
  unticked boxes,
  although that work shipped. Round 2's "delete `dependabot.yml`" was later reversed:
  Dependabot is back, and 2bace27 configures it. Tick or annotate them, or leave them as
  history.
  *Annotated on 2026-09-11 with a status line at the top of each.*
- [x] Code-scanning alerts weren't checked (the `gh` token lacks `admin:repo_hook`), and
  `cargo audit` isn't installed. Dependabot alerts (0 open) do cover `Cargo.lock`.
  *Checked on 2026-09-11. Code scanning isn't configured (default setup reports
  `not-configured`, and there's no CodeQL workflow), so there are no alerts to miss. Secret
  scanning and push protection are on. Dependabot alerts cover `Cargo.lock`, so `cargo audit`
  would only repeat them.*

## Accepted limits

Limits the owner has ruled to keep, moved here once ruled on. Still true of the app or its
tooling; listed so nobody rediscovers them.

- [x] **`session.json` is a record of a moment, not a log** (session restore, 1.6.3). Close one
  window and read on in another, and the closed one is gone from the record. Closing every
  window comes back whole.
  *Kept 2026-09-25: keeping closed windows in the record would change what closing means —
  the next launch would bring back windows the reader had closed on purpose.*
- [x] **#24: a failed folder watch drops the existing watcher** (2026-09-20 review). The next
  expand, collapse or tab switch asks again.
  *Kept 2026-09-25: `watch::watch` gives nothing back only when there is nothing to watch —
  where dropping the old watcher is right — or when every folder asked for failed. Then the
  old watcher covers either those same folders, as dead as the new one, or a folder no longer
  on show. Telling the two apart in `watch.rs` and in `set_watch`, which the file watcher
  shares, would buy nothing.*
- [x] **#25: a folder whose name is not valid UTF-8 comes back mangled** (2026-09-20 review)
  and then fails as "Not a folder". Linux only, and only through the picker: the tree hides
  such entries (`is_visible_entry`).
  *Kept 2026-09-25: the picker hands the name to the page as a string, so the bytes are gone
  before any of this app's code sees them. A fix means its own picker command and an encoded
  path type through all eleven commands that take a path — for an error row that loses
  nothing, on a platform nothing here can test.*
- [x] **A picture named by a full path outside any folder a tab has been opened from, or the
  repository it sits in, does not show** (#8, 2026-09-20 review): the asset protocol serves
  only those folders. A link to it works.
  *Kept 2026-09-25: since 320dcaa a leading slash is taken from the repository or the
  document's folder, so the only full path left is a Windows drive path — the limit is
  Windows-only. A page-side "allow this file" command would let the page widen its own scope
  and defeat it; the sound fix, Rust allowing each drive-path picture it renders, is ~25 lines
  and a change to what `render.rs` hands back, for a form documents rarely use.*
- [x] **A JSON render whose folding would stall the window is shown without fold controls**
  (#9, 2026-09-20 review) — nesting thousands deep, or a far-expanded document of very short
  lines on a re-render (`MAX_FOLD_WEIGHT` in `json.rs`). Everything else about it is as ever.
  *Kept 2026-09-25: it is the guard that ended #9's hang. A full fix is virtualized rendering.
  The middle ground — a first pass that finds the deepest level whose folds stay under the
  weight, and folds only down to it — is ~40 lines in `json.rs` and a fresh WebView2
  measurement, for documents this heavy are rare. Reopen if one turns up that needs folds.*
- [x] **A kill, a shutdown or a Quit from outside the app loses the last 500 ms of changes**
  (session restore, 1.6.3; widened to macOS 2026-09-29). A report waits 500 ms for things to
  settle — scrolling, moving or resizing a window, a tab change hard on another — and what is
  inside that wait lives only in the page.
  *Kept 2026-09-25. Closing a window waits for the report since 21384f3, but a kill sends
  nothing, and a Windows shutdown or logoff reaches `tao` as `WM_ENDSESSION`, which it turns
  straight into `RunEvent::Exit` (`WM_QUERYENDSESSION` is left unhandled there on purpose), with
  the event loop gone before any page could be asked. The macOS menu's Quit (Cmd+Q) was fixed on
  2026-09-29 (ef15e73) — see *Cmd+Q loses the last 500 ms of changes* under *Needs a Mac, a
  Dependabot run, or an older build*. On macOS a Quit from outside the app (the Dock, the app
  switcher, Activity Monitor, AppleScript), logout and shutdown still send `terminate:`, which
  `tao` ends in `applicationWillTerminate` with no page asked; holding them would take our own
  `applicationShouldTerminate:` on `tao`'s app delegate class. Kept by the owner 2026-09-29,
  with no reopen trigger.*
- [x] **#49: Add/Remove Programs shows the publisher as "montevirgen", not the signer's name**
  (2026-09-25 review). *Kept 2026-09-25: `bundle.publisher` also moves the NSIS registry key,
  losing the remembered install folder once and leaving the old key behind — worse than the
  cosmetic it would fix.*
- [x] **#50: a `//` comment in a JSONC file with bare-CR line endings runs to the end of the
  file** (2026-09-25 review) — colouring only, no text lost. *Kept 2026-09-25: old-Mac CR-only
  files are vanishingly rare.*
- [x] **A reload brings a window back as it last reported** (the navigation guard, 7060f25):
  a zoom or a folder expanded in the moment since is gone.
  *Kept 2026-09-26: the page reports within half a second of a change, and without the
  guard's recovery a reload lost every tab.*
- [x] **A document that crashes the page crashes it again on Refresh** (7060f25): the reload
  brings its tab back. Closing the window is the way out, as it always was.
  *Kept 2026-09-26: telling that document apart from the rest would mean a crash counter
  kept across reloads, for a case #51's 4 MB cap and the render bounds make rare.*
- [x] **A tab on a share that has gone away slows live reload in its window** (e904196). Each
  watch request re-checks every open file, and one on a dead host waits ~21 s whenever
  Windows' failure cache has lapsed; the other tabs' changes wait behind it. The window
  itself stays responsive, and requests a newer one replaced are skipped.
  *Kept 2026-09-26: watching per file, so a dead one cannot hold the rest, is a rewrite of
  `watch.rs` for a share that has already failed.*
- [x] **Each `more` click on a 32 MB one-line JSON file still takes ~0.3 s** (#47, e904196):
  the file is reflowed again per click, one click at a time.
  *Kept 2026-09-26: caching the reflow would hold up to 151 MB for as long as the tab is
  open; `json_region`'s `ponytail:` note says how, if the wait is ever felt.*
- [x] **The keyboard handling is the core keys only** (#37, 70e935c): no Home/End, no
  type-ahead and no `*` in the tree; focus is lost when the tab strip or the tree rebuilds for
  some other reason, such as Ctrl+Tab or a watcher re-listing; each tab's close button is a
  Tab stop of its own.
  *Kept 2026-09-26: every control works from the keyboard; the rest is polish to add when
  keyboard or screen-reader use asks for it.*
- [x] **Three routing paths have no tests** (#48, a049765): a tab dropped onto another window
  (the adopt branch hit-tests with Win32 `WindowFromPoint`), where a restored window is
  placed (the mock runtime reports no monitors), and a restore that builds several windows at
  once (the mock's window table is not thread-safe). Noted where the tests would go in
  `routing_tests.rs`.
  *Kept 2026-09-26: out of the mock runtime's reach; the drive-app skill covers them.*
- [x] **A session saved before 1.6.9 restores with every sidebar closed**: those files do not
  say whether it was open.
  *Kept 2026-09-26: the next save records it.*
- [x] **The uninstaller's "Delete the application data" was checked by hand** (04a3fdc), in
  Windows Sandbox — the silent uninstaller cannot tick it. The unticked and update cases ran
  scripted.
  *Kept 2026-09-26: re-check by hand if the NSIS hook changes.*
- [x] **A release tag's own path first runs on a real release** (08606a8). Dry runs dispatch
  from `main`, so they skip `checks`, publish only a draft, and never meet the `signing`
  environment's `v*` tag rule. A failure there shows after the tag is public.
  *Kept 2026-09-26: the fix is a re-run or a patch tag; a dispatch on a tag ref would still
  publish only a draft. The 1.6.9 run is the proof.*
- [x] **A second instance on Windows or macOS still aborts on an argument that is not Unicode**
  (009d8c8 fixed Linux only). `tauri-plugin-single-instance` 2.4.5 forwards argv with
  `std::env::args()` there too (`windows.rs:91`, `macos.rs:88`). Windows passes UTF-16, so only
  a name with an unpaired surrogate reaches it; macOS stores names as Unicode and Finder opens
  files through Apple Events, so only a terminal launch with made-up bytes does. The running
  window is untouched and the file could not open anyway (#25).
  *Kept 2026-09-26: no file manager on either can produce it, Windows has no `exec` to
  re-launch with, and it goes away with the Linux workaround once the plugin reads
  `args_os()`.*
  *Gone 2026-11-10: the plugin reads `args_os()` on Windows and macOS too since 2.5.3 (read in
  2.5.5's `windows.rs:126` and `macos.rs:89`). Not walked on either.*
- [x] **A second launch from a folder whose name is not Unicode loses its working directory**
  (found planning 009d8c8). `tauri-plugin-single-instance` sends
  `current_dir().to_str().unwrap_or_default()`, so the running app receives an empty cwd and
  resolves a *relative* argument against its own: the file is not found, or by coincidence a
  same-named file there opens. No crash.
  *Kept 2026-09-26: only a terminal hits it — file managers pass absolute paths (`%f`) — and
  re-executing cannot change what the plugin reads for the cwd. Reopen if the plugin starts
  sending the cwd as bytes, or on a report of the wrong file opening.*
- [x] **Event-modeling diagrams put attribute-free HTML on the page** (Mermaid, bf0a58b). Their
  data reaches the page as DOMPurify-filtered HTML in which a tag carrying any attribute is
  dropped, keeping its text, and no mermaid setting stops it, so they are exempt from the
  foreignObject check. Bare tags survive (`b`, `table`, `form`, `button`, `details`,
  `marquee`…); form submits are blocked in the page and the overlay. The README's Mermaid note
  says what survives.
  *Kept 2026-09-27: refusing the type loses it outright; what gets through is cosmetic.*
- [x] **Journey and venn diagrams are exempt from the foreignObject check by type, not by
  content** (Mermaid, bf0a58b). Measured text-only on mermaid 11.17.2; a later mermaid that
  put HTML in them would pass unchecked.
  *Kept 2026-09-27: a content check cannot tell mermaid's wrapper `<span style>` from a
  file's, and would let architecture's text icons back in. The release skill re-measures on
  every mermaid bump.*
- [x] **Architecture services with a text icon are refused** (Mermaid, bf0a58b):
  `service id "text"[title]`. mermaid writes that text as HTML, so a file's markup would
  become elements. Services with no icon or a named one draw.
  *Kept 2026-09-27: the refusal is the safety.*
- [x] **Any `$$…$$` in a diagram's source refuses it** (Mermaid, bf0a58b), even inside a `%%`
  comment. Math in a label would force HTML labels; the check reads the whole source.
  *Kept 2026-09-27: it errs on the safe side, and the error names what to remove.*
- [x] **A journey task name longer than two lines is clipped** (Mermaid): mermaid's task box is
  a fixed 50 px. mermaid.live draws it the same.
  *Kept 2026-09-27: mermaid's own rendering.*
- [x] **A diagram `click` URL written with an HTML entity becomes a local path** (Mermaid):
  `&#106;avascript:x` comes out as `xlink:href="&javascript:x"`, which reads as a relative
  file, so the click reveals a file that isn't there.
  *Kept 2026-09-27: harmless, and only a deliberately disguised URL writes it.*
- [x] **A JSON `more` chunk can land on no history entry** (Mermaid review loop; older than
  it). A chunk that arrives after Back or Forward to another entry on the same JSON file is
  spliced into the page, but its extent is recorded on neither entry, so the next re-render
  drops back to the shorter view; another click brings it back.
  *Kept 2026-09-27: near-unreachable. A JSON page has no links or ids of its own, so the only
  way to put two adjacent entries on one JSON file is a sidebar click on another spelling of
  the open file, such as a symlink to it. Fix, if it ever matters: record the extent on
  `shownEntry` when the chunk lands.*
- [x] **Input within a frame of a render can bank the page before its restore** (review of the
  Mermaid triage fixes; older than them). Back/Forward, or another page swapped in, before
  `renderDocument`'s restore frame runs saves the unrestored offset on the just-rendered entry.
  A cross-file anchor entry then counts as visited, and a return lands at that offset rather
  than on the heading.
  *Kept 2026-09-27: a ~16 ms window. Fix, if it ever matters: a restore-pending flag set in
  `renderDocument` and cleared in its frame, which `rememberScroll` respects.*
- [x] **A theme that animates its page background leaves the page colour behind** (review of
  the Settings footer and OS light/dark fixes; older than them). `applyTheme` reads the body
  background right after swapping the stylesheet, which under a `transition` is the start
  colour. `--page-bg` (the active tab, the top fade, the diagram overlay) keeps it until the
  next theme change or OS switch, and an overlay opened mid-transition can stay open after
  the side flips. Diagrams recover: a click on one in an outdated look redraws it.
  *Kept 2026-09-27: no bundled theme animates its background, and the themes README says not
  to. Fix, if it ever matters: a `transitionend` listener on body that re-reads both.*
- [x] **A Windows contrast theme doesn't redraw diagrams** (same review; older, unverified).
  `forced-colors` can change the page's colours without a `prefers-color-scheme` change, so
  no redraw fires; diagrams keep their palette until a click on one or the next render.
  *Kept 2026-09-27: niche, and a click or the next render recovers. Fix, if it ever matters:
  also listen to `matchMedia("(forced-colors: active)")`.*
- [x] **Tabbing onto Settings' Done may nudge the dialog's scroll** (same review;
  unconfirmed). Done sits in the pinned footer, inside the `scroll-padding-bottom` zone, so
  focusing it can scroll the dialog toward its end.
  *Kept 2026-09-27: harmless; the Tab walk and a click on Done both pass.*
- [x] **The diagram frame's answer is trusted, as mermaid's own in-page output was** (Mermaid
  pipeline, 7a63106). The frame's markup is trusted as mermaid's own: nothing checks that the
  string a render comes back with is really mermaid's SVG rather than something else the
  frame's script sent.
  *Kept 2026-09-27: the frame is sandboxed to scripts alone with no origin. Against one a bug
  or a compromise turned hostile, the page's CSP (`script-src 'self'`, no inline script) blocks
  script, and the page checks styles itself: the drawing's root must carry the id the page
  asked for, only that root is inserted, and every rule in it must be scoped under it. The CSP
  does not cover styles.*
- [x] **A swimlane group named like another figure's own root id keeps its raw id** (Mermaid
  pipeline, d730f11). `Mermaid-12` written as a swimlane group name inside the figure whose own
  root is `Mermaid-1` collides with it after renaming.
  *Kept 2026-09-27, owner's call: self-inflicted, and reachable only inside one document that
  names a group after another figure's internal id.*
- [x] **`@keyframes` in a diagram's `themeCSS` stay global** (Mermaid pipeline, c241696). The
  style check that refuses an unscoped rule exempts `CSSKeyframesRule`, since a keyframes name
  has no selector to scope.
  *Kept 2026-09-27: harmless here — the app defines no animations of its own for a diagram's
  keyframe names to collide with.*
- [x] **C4 relationship labels are mermaid's fixed `#444444` on every theme** (Mermaid pipeline,
  efc2b50). No `themeVariables` key reaches them; 1.5–1.9:1 contrast on a dark theme.
  *Kept 2026-09-27, owner's call, as on GitHub: mermaid has no key for this label to take.*
- [x] **Author-chosen diagram fills are not adjusted to the theme** (Mermaid pipeline, efc2b50).
  A diagram's own `classDef`/`style`/box colours always apply, in both colour modes, as on
  GitHub.
  *Kept 2026-09-27, owner's call: the author chose those colours for that diagram; adjusting
  them would be recolouring what the file itself wrote.*
- [x] **Both Solarized themes' category labels read at ~3:1** (Mermaid pipeline, efc2b50).
  Category colours target 4.5:1 against the text, or 3:1 on a theme whose own text is under
  5:1 on its page — both Solarized themes are 4.1–4.7 — since a higher bar left the colours,
  and the lines mermaid draws in them, barely apart from the page (1.04–1.11 measured).
  *Kept 2026-09-27, owner's call: distinct hues with ~3:1 labels, over pale, near-identical
  tints.*
- [x] **Radar rings are drawn at 0.06 opacity in the theme's colours, not mermaid's 0.3**
  (Mermaid pipeline, b6b2798). mermaid's `radar.graticuleOpacity` default is 0.3; its five
  nested, filled rings stack to about 83% and band solid on both sides of the curve under the
  theme's palette.
  *Kept 2026-09-27, owner's call: viewed on github-dark and github-light, 0.06 leaves the rings
  faint and the curve clear.*
- [x] **A sequence diagram's `link`/`links` on an `actor`/`boundary`/`control`/`entity`
  participant fails the whole diagram** (Mermaid follow-ups, c4b4b89). mermaid's own menu-drawing
  code errors on those participant kinds; the diagram is refused rather than only losing its
  links.
  *Kept 2026-09-27, owner's call: a mermaid bug — revisit on a mermaid version bump.*
- [x] **`#` in a sequence `link`/`links` line starts a comment** (Mermaid follow-ups, c4b4b89),
  anywhere in the link, so no link in a sequence menu can carry a `#` fragment (`notes.md#part`
  and `https://x/#a` are cut too). A relative file or a web address without a fragment works.
  *Kept 2026-09-27, owner's call: documented in README.md.*
- [x] **A `database`/`queue` participant's bottom box doesn't open its link menu** (Mermaid
  follow-ups, c4b4b89): only the top box and the lifeline are matched to a participant's name, and
  a database/queue's bottom box is drawn with no `rect.actor[name]` to match. Its top box, its
  lifeline and the full-window overlay all still work.
  *Kept 2026-09-27, owner's call.*
- [x] **`url(#…)` text inside a link's own URL is rewritten by `renameIds`** (Mermaid pipeline,
  d730f11): a diagram link whose URL contains `url(#id)` naming one of the drawing's ids has
  that id renamed with the drawing's.
  *Kept 2026-09-27, owner's call.*
- [x] **The diagram frame is trusted to send gantt links for any diagram** (Mermaid follow-ups,
  910546d): the page wraps whatever tasks the frame's answer names.
  *Kept 2026-09-27, owner's call: the same trust boundary as the SVG's own `<a>` links.*
- [x] **`renameIds` doesn't rewrite `aria-owns`/`aria-controls`** (Mermaid pipeline, d730f11):
  only `aria-labelledby` and `aria-describedby` are treated as id lists.
  *Kept 2026-09-27, owner's call: mermaid doesn't emit them.*
- [x] **The rightmost actor's link menu can be clipped at the viewBox edge** (Mermaid follow-ups,
  c4b4b89): it can run past the drawing's edge, where it is cut off.
  *Kept 2026-09-27, owner's call: mermaid's own layout.*
- [x] **A gantt task named with its diagram's own root-prefixed id keeps it** (Mermaid pipeline,
  d730f11): the draw-time rename skips ids already under the root, so a task named
  `Mermaid-3x0zoom` or `Mermaid-3x2` could clash with the overlay copy or a repeat.
  *Kept 2026-09-28, owner's call: the author would have to guess the app's id counter.*
- [x] **drive-app on macOS: `macdialog.sh` types ASCII paths only** (2026-09-28,
  `archive/plans/drive-app-macos.md`). It types the path with System Events `keystroke`, through
  the keyboard layout, so a character the layout lacks may be dropped.
  *Kept 2026-09-28, owner's call: the repo's paths are ASCII, and a walk that needs another path
  can open it with `eval "openTab(…)"` instead of the dialog.*
- [x] **drive-app on macOS: the clipboard backup keeps text only** (2026-09-28,
  `archive/plans/drive-app-macos.md`). `pbpaste` / `pbcopy` around a copy-button check lose an
  image, a file or rich text on the owner's clipboard.
  *Kept 2026-09-28, owner's call: `macos.md` says to ask first when the clipboard may hold one,
  and such checks are rare.*
- [x] **drive-app on macOS: WebKit's data goes to the real `~/Library`** (2026-09-28,
  `archive/plans/drive-app-macos.md`). The scratch `HOME` isolates the app's own settings, but
  WebKit ignores `HOME` and writes to `~/Library/WebKit/t4-markdown-viewer` and
  `~/Library/Caches/t4-markdown-viewer` (measured).
  *Kept 2026-09-28, owner's call: those folders belong to the unbundled dev binary, apart from
  the installed app's, and hold nothing the app relies on.*
- [x] **drive-app on macOS runs on the owner's desktop** (2026-09-28,
  `archive/plans/drive-app-macos.md`). There's no Xvfb: debug windows open on the real screen
  and take focus, real input needs the app in front, and the owner's own pointer reaches the
  page mid-walk (seen in an event log).
  *Kept 2026-09-28, owner's call: inherent to macOS; `macos.md` warns before a launch and asks
  the owner to keep off the trackpad during real-input checks.*
- [x] **The `webdriver` feature isn't built in CI** (2026-09-28,
  `archive/plans/drive-app-macos.md`). CI's clippy and tests run without it, so the gated plugin
  line in `main.rs` is never compiled there, and `Cargo.lock` carries the plugin's 21 packages
  (no existing version changed; the default build's graph is identical, measured).
  *Kept 2026-09-28, owner's call: a broken feature build shows at the first walk's build step,
  which is where it matters.*
- [x] **drive-app on macOS: `macpt.sh` assumes page zoom 1** (2026-09-28,
  `archive/plans/drive-app-macos.md`). It maps CSS px to screen points 1:1; a zoomed page would
  send every real click and drag off target.
  *Kept 2026-09-28, owner's call: nothing zooms the page today, and a wrong landing shows at
  once in the `eval` that checks each step.*
- [x] **On the owner's Mac, a link's hand-off to the browser can't be watched** (2026-10-07,
  the Tauri 2.12 walk, W6). The app stayed on its page and handed `https://example.com` to the
  system, but the Mac's https handler is Choosy, a browser chooser, so where it went wasn't seen.
  Windows (Edge) and Linux (Firefox) opened it; the opener plugin's 2.7 changes are refactors.
  *Kept 2026-10-07, owner's call, no trigger.*
- [x] **The AppImage's pickers likely list a `usr` shortcut into the mount** (2026-10-07,
  `archive/plans/tauri-cli-2.12.md` W3). AppRun starts the app in the AppImage's mount
  (`/tmp/.mount_*/usr`), and GTK3 lists the working folder among a picker's sidebar shortcuts;
  seen, not clicked (XTEST can't reach those dialogs under GNOME 50). The working folder must
  stay: the gtk hook points WebKit's helper paths at `././`. The pickers themselves start at home
  or the document's folder. t4-git-ui keeps the same.
  *Kept 2026-10-07, owner's call, no trigger.*
- [x] **Un-maximizing a restored window loses where it was before the maximize** (added
  2026-10-07, the Tauri 2.12 walks). A window maximized at quit comes back maximized; un-maximized,
  it takes the default 1100×860 at the screen's corner (Windows: -8,-8; Mac: 0,34), not its
  earlier size and place. By design: `session.rs:113-118` keeps only a maximized frame's
  position, to pick the monitor, so un-maximizing doesn't leave a screen-sized window; the
  earlier rect is never saved. t4-git-ui saves it (its N6, about 100 lines).
  *Accepted 2026-10-07. Reopen on a report, or if the session-restore plan touches frames.*
  *Reopened by the session-restore plan, which touched frames, and fixed 2026-10-08, 77f73cd
  (`archive/plans/session-restore.md` Task 3): a maximized window keeps its last normal rectangle
  (while that is on the monitor it is maximized on; always on Wayland) and gets it before the
  maximize; full screen and a window not yet shown keep the last frame. Walked: exact on Windows and
  the Mac over two relaunches and through *Reopen*; a 1.7.3 file un-maximizes to the default size,
  not the screen's; Wayland keeps the size; X11 keeps the size but not the place (deferred,
  `open-items.md`).*
- [x] **A move followed by a maximize within half a second keeps the older normal place**
  (2026-10-08, the session-restore change review). Frame reports wait 500 ms, so a window moved and
  maximized inside that (dragged to the top edge on Windows) keeps its pre-move rectangle as the
  normal one and un-maximizes there after a restart. A real fix needs the OS's restore rectangle,
  which Tauri doesn't expose; t4-git-ui has the same gap.
  *Kept 2026-10-08, owner's call, no trigger.*
- [x] **A real click on a back window's × brings it back in front** (2026-10-08,
  `archive/plans/session-restore.md`, ruling R10). The click activates the window before it closes
  (reasoned, unmeasured; Windows, and GNOME with click-to-focus), so it ranks as the last used, as
  before the plan. Closes that don't activate it (a taskbar thumbnail's ×, *Close all windows*, the
  macOS red button on a background window) keep the stacking (walked).
  *Kept 2026-10-08, owner's call, no trigger.*
- [x] **Closing the window with an unsaved document font edit loses it** (2026-10-09,
  `archive/plans/document-font.md`, ruling D5). The name typed in Settings › *Document font* saves on
  Enter, on leaving the field and on closing the dialog; closing the whole window instead drops it.
  *Kept 2026-10-09, owner's call: closing the window fires no dialog `close`, and a save on the
  way out might not finish.*
- [x] **A window still starting can miss a font change made in another window at that moment**
  (2026-10-09, `archive/plans/document-font.md`, ruling R4). A change saved between the new window's
  `get_settings` and its `doc-font-changed` listener leaves it on the old font until the next
  change. *Kept 2026-10-09, owner's call: as the diagram colours and open mode already can; it
  needs two windows and a save in the same moment.*
- [x] **Diagrams drawn while the diagram frame's fonts are late keep fallback-sized labels**
  (2026-10-09, `archive/plans/document-font.md`, ruling R5). A new diagram frame waits up to 2 s for
  Libron's faces; past that it draws in the fallback, and those drawings are cached, so their
  labels sit slightly off until a theme or font change or a restart. *Kept 2026-10-09, owner's
  call: the handover took 37 ms and 21 ms on WebView2 and 9 ms on the Mac (Task 4 checks).*
- [x] **On Linux, an app started with no document drops the preloaded Libron faces** (2026-10-09,
  the document font's change review). WebKit unloads a page's `@font-face` faces when a
  stylesheet changes, so boot loads them after the theme; but WebKitGTK unloads them again when
  the hidden window is shown, for a reason of its own. Started on a document, they survive; the
  Mac and Windows keep them. WebKit reloads a face as text uses it, and no run showed a frame in
  another font (first sampled frame onward; diagrams draw from their own copy).
  *Kept 2026-10-09, owner's call, no trigger.*
- [x] **Find searches text the app writes into the document** (2026-10-09,
  `archive/plans/find-in-document.md`, ruling R5). A diagram's error line, a footnote's "↩" and a
  footnote number next to its word ("word1"; "word" still matches) are part of what find reads.
  *Kept 2026-10-09, owner's call, no trigger.*
- [x] **On macOS, Control+F opens find too** (2026-10-09, `archive/plans/find-in-document.md`, ruling
  R6), in text fields included, where it would move the caret one character. Control+N,
  Control+W and Control+O already do the same.
  *Kept 2026-10-09, owner's call, no trigger.*
  *Lifted 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, ruling Q3): the Mac's shortcuts are
  Cmd-only, so Control+F reaches the text field.*
- [x] **No find highlights on a Mac without Safari 17.2 or later** (2026-10-09,
  `archive/plans/find-in-document.md`, ruling F). The highlights use the CSS Custom Highlight API, which
  every engine measured has; a macOS 13 or 14 Mac that never took Safari 17.2+ lacks it (from
  knowledge, not measured). There the bar still counts, steps and scrolls to each match, with
  nothing painted.
  *Kept 2026-10-09, owner's call, no trigger.*
- [x] **Enter within ~50 ms of Ctrl+Tab steps the old tab's matches** (2026-10-10, the find
  change review, Linux walk). Find learns of a new page when its DOM changes; an Enter that lands
  before the new tab's content does (6 ms after Ctrl+Tab to a tab with 25 diagrams, whose content
  arrived 50-158 ms later) steps the old page, and the new page then shows "N matches" with none
  current. From 18 ms on, Enter lands on the new page (Linux and Windows).
  *Kept 2026-10-10, owner's call, no trigger.*
- [x] **Past find's 1,000-match cap, Enter goes back to the first match** (2026-10-10, the find
  change review). Deep in a document with more than 1,000 matches, none of the first 1,000 is on
  screen, so the first Enter jumps to match 1 at the top (Shift+Enter to match 1,000). The cost of
  the cap, set for paint time (`archive/plans/find-in-document.md`, ruling H).
  *Kept 2026-10-10, owner's call, no trigger.*
- [x] **Find re-indexed a fully loaded big JSON on every fold or "more"** (added 2026-10-09,
  `archive/plans/find-in-document.md` R8). With every chunk of a 9.75 MB JSON loaded, each fold or "more"
  froze the window 0.8-1.9 s while the find bar was open (8-21 s on a memory-starved VM).
  *Lifted 2026-10-10 (the change-review fix, ruling T2): above 250 000 text nodes a change
  inside the page waits, and the count says " (changed)"; Enter or typing re-indexes once
  (0.6-0.8 s on the fully loaded file, the Mac). Walked on all three.*
- [x] **A heading's underline stops at the reading width** (added 2026-10-11,
  `archive/plans/reading-width.md`). Themes that rule a line under headings (github-light, github-dark
  and their blue variants) drew it across the whole window; headings sit in the reading column
  now (`archive/plans/reading-width-centred.md`), so it ends at the column's edge, as the `---` rule and
  the footnotes' border do.
  *Kept 2026-10-11, owner's call, no trigger: it lines up with the text it underlines.*
- [x] **A paragraph holding an image wasn't held to the reading width** (added 2026-10-11,
  `archive/plans/reading-width.md` L1). With a per-element width cap, a `p` holding any `img` kept the
  whole window, so an inline icon's paragraph ran full width.
  *Lifted 2026-10-11 (`archive/plans/reading-width-centred.md`): the centred column holds every block;
  a picture alone in its paragraph steps out, an inline one stays in its line.*
- [x] **A list item holding wide content wasn't held to the reading width** (added 2026-10-11,
  `archive/plans/reading-width.md` L2). Its own text ran the full width.
  *Lifted 2026-10-11 (`archive/plans/reading-width-centred.md`): the item's text stays in the column;
  only its wide content steps out.*
- [x] **Indented text ended right of the paragraphs' edge** (added 2026-10-11,
  `archive/plans/reading-width.md` L3). Lists, quotes and definitions added their indent on top of the
  width.
  *Lifted 2026-10-11 (`archive/plans/reading-width-centred.md`): indents sit inside the column, so every
  right edge meets it.*
- [x] **Settings tabs: three small things the walks found** (added 2026-10-11, the Settings tabs
  checks on all three engines). General is about 845 px tall, so it scrolls a little even in a
  768-860 px window (the title, tabs and Done stay pinned). On WebKit (Mac and Linux) a mouse
  open shows a focus ring on the General tab, as the old dialog did on the theme dropdown; and
  on the Mac, ←/→ after a mouse click on a tab move the focus without a ring until Tab is
  pressed.
  *Kept 2026-10-11 (owner): the scroll is one short move; the rings are the engine's own
  focus-visible rules, and the selected pill shows where you are.*
- [x] **The tab switcher doesn't know a tab's heading until the tab has been shown** (2026-10-17,
  `archive/plans/tab-switcher.md`, ruling G). A tab restored from the session or dragged in from another
  window is found by name and folder only until it is first shown; saving headings would change
  what each window reports and what Rust stores.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **A background tab's heading goes stale in the tab switcher** (2026-10-17, the tab switcher
  walks). A heading is read when its tab is shown, so one changed on disk in a tab you aren't
  looking at is searched and shown as it was until you visit it. Name and folder are always
  current.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **The tab switcher's folder line can end up to one letter short of its box** (2026-10-17,
  the tab switcher walks). The line is cut at whole characters and fitted 1 px inside its box:
  measured gaps 1-9 px, each narrower than the next letter, except a few rows where a "w" would
  have fitted by 0.2 px but for the 1 px. The margin keeps the end of the path, where matches
  usually are, from being clipped where canvas and page round a width differently.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **A match in a cut part of a switcher row shows no bold** (2026-10-17, the tab switcher
  walks). Names and headings are cut at the end and folders at the start, so a match in the cut
  part finds the row without showing why: `C:` at 420 px, or the end of a long heading. The
  row's tooltip has the full path.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **A one-letter word in the tab switcher matches nearly every row** (2026-10-17, the tab
  switcher walks). Words match the folder path too (ruling A), and long paths hold almost every
  letter and digit: "doc 1" lists every tab. Name and heading matches still rank first.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **Resizing the window with the tab switcher open re-cuts every folder line per resize
  event** (2026-10-17, the tab switcher's change review). Estimated, not measured: 3-6 ms a
  redraw on WebView2, 5-15 ms on WebKitGTK, up to ~35 ms on WebKit with a query matching every
  folder. No walk saw a stutter, though none timed it.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **Holding Enter can reopen the tab switcher** (2026-10-17, the tab switcher's change
  review; reasoned, not tested). Opened from the magnifier by keyboard, a pick puts focus back
  on the button, and an Enter held past the key repeat presses it again. Esc closes it.
  *Kept 2026-10-17, owner's call, no trigger.*
- [x] **Resizing the window doesn't bring the active tab back into the strip** (2026-10-18,
  `archive/plans/tab-strip-follow-ups.md`, ruling Q8). The strip scrolls to the active tab only when the
  tab or its document changes, so a window made narrower can leave the active tab off-screen
  until the next switch.
  *Kept 2026-10-18, owner's call, no trigger.*
- [x] **A tab cut off by 1 px doesn't let a plain wheel scroll the strip** (2026-10-18, the
  tab-strip change review, Windows). The strip's wheel test allows 1 px of slack for display
  rounding, so a last tab cut by exactly 1 px reads as fitting, and the wheel scrolls the page.
  Shift+wheel and switching to the tab still show it.
  *Kept 2026-10-18, owner's call, no trigger.*
- [x] **drive-app on macOS: other menu shortcuts vs the page are unmeasured** (added
  2026-09-28, `archive/plans/drive-app-macos.md`). A real Shift+Cmd+W was seen reaching the page
  before the menu. Whether Cmd+H/M and the Edit menu's Cmd+A/C/V/X/Z did too was unknown.
  *Lifted 2026-10-18 (`archive/plans/tab-strip-follow-ups.md`, its trigger): with real keys, the page
  sees each and leaves it alone, and the menu or the text system acts. Cmd+H hides the app,
  Cmd+M minimizes the window, and select all, cut, copy, paste, undo and redo work in the tree
  filter and the find bar; in the document, Cmd+A and Cmd+C select and copy its text.*
- [x] **A sequence diagram's menu reopened by a redraw keeps its old shift** (2026-10-24,
  `archive/plans/real-deferred-items.md`, triage). A menu opened by mouse on a tall diagram sits
  where it was clicked, shifted down from its default spot; a light/dark redraw reopens it with
  the same `transform`. If the new look's font changes the drawing's size, it may sit slightly
  off.
  *Kept 2026-10-24 by the owner. Reasoned at the time, not the owner's words: the menu stays
  open and in reach, and recomputing the shift would need the click point kept across the
  redraw.*
- [x] **VoiceOver adds the diagram's label when Tab enters its first actor** (2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). "Alice, collapsed, button, Diagram – Enter
  opens it full window, group" (measured); Narrator says the label again on re-entry too.
  *Kept 2026-10-25: that's how readers announce entering a named group, and the label carries
  the Enter hint.*
- [x] **Tab in the full-window diagram view stops once on the page** (2026-10-25,
  `archive/plans/real-deferred-items.md`, triage; predates it). The cycle runs −, +, Fit, ×,
  then one unseen stop on the document before the buttons again (measured on the Mac); nothing
  behind the view is reached.
  *Kept 2026-10-25: the browser's own cycle through a modal dialog (reasoned); one extra Tab,
  nothing exposed.*
- [x] **Orca repeats a failed diagram's error once after Up** (2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). Focus goes to the error paragraph; one Up
  reaches the code's last line, and Orca then says the error again, since focus stays on the
  paragraph while its reading position moves (measured on Linux).
  *Kept 2026-10-25: Orca's own reading, and minor.*
- [x] **A focused link's underline in a diagram is thinner than an unfocused one** (2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). About 1 px in the accent against about 2 px
  (Windows VM zooms): the focused text has `stroke: none`, which ended the faux-bold the accent
  stroke gave it.
  *Kept 2026-10-25: cosmetic, and the cost of the weight matching.*
- [x] **Tab reaches a mouse-opened actor menu's links after every actor** (2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). mermaid draws every menu at the end of the
  drawing, so they paint on top; a menu opened by mouse is reached by Tab from elsewhere only
  after all the actors. A menu opened from the keyboard takes focus at once, and Tab past its
  last link goes to the next actor (measured).
  *Kept 2026-10-25: only when mouse and keyboard mix, and every link stays reachable.*
- [x] **A note in a sequence diagram is read between two actors** (2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). Narrator went "… C, A note over two, B, …"
  through a diagram with a note, where mermaid puts the note in the drawing; the reorder leaves
  it there.
  *Kept 2026-10-25: moving it would change what's drawn on top, and it reads as it did.*
- [x] **On macOS at 300%, find's next match in a wide table can sit up to 3 px off the box's
  centre** (2026-11-13, `archive/plans/document-zoom.md`, the walk). 2.7 px in a wide table
  at 700 px and 300%, against the plan's 2 px; 0.7 to 1.9 px in the other cases, and Windows
  and Linux pass (measured). Reasoned: the Mac's WebKit keeps a box's sideways scroll in
  whole document px, and one is 3 window px at 300%.
  *Kept 2026-11-13: the match is in view and the difference can't be seen; rounding the
  scroll would make Windows, exact today, up to 1.5 px off.*
- [x] **WebKit doesn't draw body text smaller than 9 px** (2026-11-13,
  `archive/plans/document-zoom.md`, Task 1). At 50% zoom the text stops shrinking at 9 px on
  Linux (measured) while the layout goes on to half size.
  *Kept 2026-11-13: the engine's own floor, and only at the two lowest levels.*
  *Looked at again 2026-11-17 (`archive/plans/zoom-text-floor.md`): it reaches further than
  that, and WebKit has changed the rule upstream. Kept again, now with a trigger:
  `open-items.md`, Accepted limits, "On macOS and Linux, text stops shrinking when a
  document is zoomed far out".*
- [x] **On Linux at 150%, a box that steps out of the reading column scrolls 1 px sideways**
  (2026-11-13, `archive/plans/document-zoom.md`, Task 1b and the walk). A wide table, diagram
  or picture; measured.
  *Kept 2026-11-13: one px of rounding in the engine, with nothing cut off.*
- [x] **A diagram wider than the pane starts at the pane's width when zoomed, then scrolls in
  its box** (2026-11-13, `archive/plans/document-zoom.md`, Task 1c). Zoomed in, it grows past
  the pane and its own box scrolls, as a wide table's does.
  *Kept 2026-11-13: the whole drawing stays reachable, and the full-window view is one click
  away.*
- [x] **The full-window diagram view and a picture keep their own zoom** (2026-11-13,
  `archive/plans/document-zoom.md`, ruling 4). The document's level doesn't reach them, and
  the same keys there zoom the picture or the diagram, as before.
  *Kept 2026-11-13: by design; each has a zoom of its own that fits it to the window.*
- [x] **A zoom step holds the top of the line under the pointer, not the point itself**
  (2026-11-13, `archive/plans/document-zoom.md`, the walk). Within the line the text grows
  around its top, so the pointer ends a little lower in the same line. And the step that
  makes up what the last one lost (`zoomHeld`) can take another line for the held one when a
  different document or a re-wrap has exactly the same height at the same scroll offset, or
  when the pointer moved sideways onto text of another size on the same row: that line is
  moved up to about 3 px, once (reasoned by the review, not measured).
  *Kept 2026-11-13: by design, and the two mix-ups need a coincidence and don't add up.*
- [x] **A few diagrams differ from 1.8.11 in anti-aliasing** (2026-11-13,
  `archive/plans/document-zoom.md`, the walk). A drawing's `em` lengths are rewritten to px
  when it is drawn, so its labels keep their places under zoom. Every label sits where it
  did, within 0.5 px, but a class diagram on Windows and the state and gantt drawings in the
  Mac's full-window view differ in a few hundred edge pixels (measured).
  *Kept 2026-11-13: not visible by eye.*
- [x] **Three small choices in document zoom** (2026-11-13, `archive/plans/document-zoom.md`,
  the build). A step asked for at 50% or 300% shows the toast again with the same level. A
  window with no tab sends no session report on a change of level. `Ctrl`+wheel over the bar
  or the sidebar scrolls as before; only the document's pane takes it as zoom.
  *Kept 2026-11-13: each is the simplest behaviour that tells the reader what happened.*
- [x] **On Ubuntu 26.04, the update from 1.9.1 or older still does not come back by itself**
  (2026-11-16, `archive/plans/appimage-child-environment.md`, triage). The version being replaced
  does the restart, and those are already out. The AppImage closes, the file on disk is the
  new version, and it has to be started by hand once (measured, 1.8.11 to 1.9.1). The first
  update that comes back is the one from the release carrying the fix.
  *Kept 2026-11-16, owner's call, no trigger: nothing can change a version already
  installed.*
- [x] **On Ubuntu 26.04, a link from an AppImage of 1.9.1 or older opens in the fallback
  browser, not the default** (2026-11-16, `archive/plans/appimage-child-environment.md`, the walk).
  `xdg-open` cannot look up the default with the AppImage's libraries and falls back to
  `x-www-browser`, the Firefox snap on a stock install (traced). Reasoned: a mail link goes
  to that browser too, and nothing opens where no fallback browser can start.
  *Kept 2026-11-16, owner's call, no trigger: fixed by updating.*
- [x] **`PYTHONDONTWRITEBYTECODE=1` still reaches a program the AppImage starts**
  (2026-11-16, `archive/plans/appimage-child-environment.md`). The launcher sets it and it names no
  path in the mount, so the cleaning leaves it; a Python program started by a link writes no
  `.pyc` files. Not seen to change anything else.
  *Kept 2026-11-16, owner's call, no trigger.*
- [x] **A start folder inside another AppImage's mount is not recognised** (2026-11-16,
  `archive/plans/appimage-child-environment.md`, plan review pass 5). The AppImage started from a
  program that itself runs in its own AppImage's mount has that mount as its start folder,
  so a link's program, or the restarted app, runs in a folder that goes when that other
  program exits (reasoned, not walked).
  *Kept 2026-11-16, owner's call, no trigger: rare, and telling such a folder apart would be
  a guess at other mounts' names.*
- [x] **A program the AppImage starts is not told it came from an AppImage** (2026-11-14,
  `archive/plans/appimage-child-environment.md`, triage). `APPIMAGE`, `ARGV0` and `OWD` are removed
  for a link's program and for the restarted app, which gets its own from its launcher
  (`APPIMAGE` and `OWD` measured). A program that reads them would otherwise take itself for
  this AppImage: a Tauri app started later from that browser would restart into this image
  (read in Tauri's source).
  *Kept 2026-11-14, owner's call, no trigger: by design.*
- [x] **Two link checks were not run in the AppImage environment walk** (2026-11-16,
  `archive/plans/appimage-child-environment.md`, the walk). The update dialog's release-notes button
  on Windows and macOS: a debug build is offered no update; the Linux walk clicked it, and
  it calls the same command as a link in a document, which was clicked on both. A mail link
  on a real Linux desktop: the hidden session's stub handler got it, and by hand only an
  `https` link was clicked.
  *Kept 2026-11-16, owner's call, no trigger.*
- [x] **A zoom level off the ladder reads as 100% in 1.9.2 and older** (2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, triage). Since the smooth pinch a saved level may be
  any whole percent from 50 to 300 (137%, say), where it was one of thirteen. A copy of 1.9.2
  or older that reads the same `config.json` takes such a level for 100%, as it took any
  hand-edited one. It matters only to someone who goes back to an older copy.
  *Kept 2026-11-17, owner's call, no trigger.*
- [x] **On macOS a pinch moves at 60 frames a second at most, on a 120 Hz display too**
  (2026-11-17, `archive/plans/smooth-pinch-macos.md`, the trial). The page's
  `requestAnimationFrame` runs every 16.66 ms on the owner's MacBook Pro, whose display is
  120 Hz (measured). It is how the webview renders, not something the app sets.
  *Kept 2026-11-17, owner's call, no trigger.*
- [x] **The release build's pinch is unwalked** (added 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, triage). Every walk drove a debug build with the
  `webdriver` feature; the release has no driver. The pinch's code is the same in both.
  *Accepted 2026-11-17. Closes when the owner has pinched a document in the first release
  that carries it.*
  *Closed 2026-11-17: the owner pinched a document in the released 1.9.3 on their Mac,
  "looks good".*
- [x] **At a document's end, zooming out lands the page off** (2026-11-17,
  `archive/plans/hidden-tab-place.md`, the walks). The page at a lower level is shorter, and
  where the line held would need a scroll past its end, the page stops at its end: the last
  one or two of twenty places moved 57 to 724 px on Windows, 212 to 551 px on Linux and 273
  to 555 px on macOS, with the tab on screen and away alike, on 1.9.3 too (measured; on
  Windows the page was read at exactly its scroll limit). The same at a document's top.
  *Kept 2026-11-17, owner's call, no trigger: a page cannot scroll past its ends.*
- [x] **A copy of 1.9.3 or older keeps a tab's banked place without knowing it** (2026-11-17,
  `archive/plans/hidden-tab-place.md`, review; reasoned). It ignores the `at` of an entry in
  `session.json` and writes it back unchanged, so after a step back to an old copy and
  forward again a place can be older than the offset beside it. It is used only if the level
  also changed in between.
  *Kept 2026-11-17, owner's call, no trigger.*
- [x] **A paragraph followed by a line holding only `:` or `~` is now a description list**
  (added 2026-11-30, `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). Since comrak 1.2
  the paragraph becomes a term with empty details, where it was a plain paragraph; it needed a
  space or tab after the mark before.
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **A task box needs a space, a tab or the line's end after its `]`** (added 2026-11-30,
  `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). Since comrak 1.2, `- [x]**b**`, and
  a box followed at once by a code span, are list items with the brackets as text, where they
  were checkboxes. GitHub's own rule is the same (from knowledge).
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **A reading place saved on a list item before the comrak bump may fail to restore once**
  (added 2026-11-30, `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). comrak 1.2
  computes where lists and list items end differently, and `placeMark` in `app.js` keeps the
  whole `data-sourcepos` value. Reasoned, not measured. The next save of the place is in the new
  form. The repo's 87 Markdown files and the two test fixtures render byte for byte the same
  under both versions once `data-sourcepos` values are taken out (measured).
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **The other comrak changes between 0.59.0 and 1.2.0 were read and not run** (added
  2026-11-30, `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). They were read from
  comrak's changes by a sub-agent, not run in the app:
  - autolinks: edge changes for hosts ending in `.` or `_` and for emails written with escapes;
  - footnotes: a reference is one only if its label is defined, and a label defined twice keeps
    one definition (seen by accident: a fixture repeated three times over, so that it defines
    `[^1]` three times, renders its notes differently);
  - runs of `~`: edge changes for mismatched runs;
  - front matter: a change in where it ends;
  - nesting: one limit of 100 for every container.

  What was measured: the repo's 87 Markdown files and the two test fixtures render byte for
  byte the same under both versions once `data-sourcepos` values are taken out.
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **The two worst cases the size limits allow render slower on comrak 1.2** (added
  2026-11-30, `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). Measured in a build
  optimised as the release is, on Windows 11, three renders each: 4 MB of `*a* ` 1.11 to 1.13 s
  before and 1.22 to 1.28 s after (8% to 15%); a table at the padding limit 154 to 160 ms before
  and 184 to 190 ms after (15% to 23%). The footnote worst case is about 40% faster (1.17 to
  1.23 s before, 0.70 to 0.73 s after) and ordinary text is the same. No limit was moved.
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **What the three walks of the comrak bump did not cover** (added 2026-11-30,
  `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). On macOS, console errors were not
  read and which window was in front after the second opened was not checked. On Ubuntu the walk
  ran under Xvfb, so how windows stack on a real GNOME desktop is not tested. On Windows the
  console was read from about 1 s after load. All six steps passed on all three (Windows 11 Pro
  10.0.26300, macOS 26.7.1, Ubuntu 26.04.1), and no console error was seen on Windows or Ubuntu.
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **`regex-automata` is built without its full DFA engine** (added 2026-11-30,
  `archive/plans/comrak-features-and-licence-list.md`, triage). `fancy-regex`, which left with
  `comrak`'s default features, had turned on its `dfa`, `dfa-build`, `dfa-search`, `nfa` and
  `perf` features, on every platform (measured: `cargo metadata`'s resolved features, before and
  after). `regex` still uses the crate, for `tauri-utils` and `urlpattern`. Every engine gives
  the same matches (from knowledge of the crate's contract, not tested), so only speed could
  differ, on patterns small enough for a full DFA; that speed is not measured. The app's
  capabilities name no remote URL patterns. In the same way `rustix` lost `termios` on Linux and
  macOS, which no crate that stays asks for; CI passed on all three platforms. No other crate
  that stays changed its features.
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **The exe size saved by dropping `comrak`'s default features is from a plain build**
  (added 2026-11-30, `archive/plans/comrak-features-and-licence-list.md`, triage). 7,883,264
  bytes before and 7,272,960 after, 610,304 (7.7%) smaller, with `cargo build --release --locked
  --features tauri/custom-protocol` on Windows 11 (measured). Unsigned, and not built by `cargo
  tauri build` as the release is. The installers were not built, and macOS and Linux were not
  measured.
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **Build and render times were not measured for the `comrak` features change** (added
  2026-11-30, `archive/plans/comrak-features-and-licence-list.md`, triage). The time of a clean
  build before and after was not measured (after, the release build compiled 295 crates in 1 min
  42 s on the owner's PC; the build before it was not a clean one). Render times were not
  measured either; the renders themselves are the same byte for byte on the 88 tracked Markdown
  files (measured).
  *Kept 2026-11-30, owner's call, no trigger.*
- [x] **`notify`'s warning that FSEvents misbehaves past a tenth of the open-file limit was not
  reproduced** (`notify` 9 bump, `archive/plans/notify-9.md`). Its source says that past about a
  tenth of the limit FSEvents closes a descriptor the process owns. On macOS 26.7.1 the app on
  8.2.2, started at a limit of 256, watched 41 folders with no fault and nothing in the terminal.
  Not tested further.
  *Kept 2026-11-30: nothing was seen to fail, and the app now raises its limit at start.*
- [x] **No open-file limit was read from an app that Finder started** (`notify` 9 bump,
  `archive/plans/notify-9.md`). The walks launched the app from a shell with the soft limit set to
  256, the figure `launchctl limit maxfiles` gives.
  *Kept 2026-11-30: the app sets its own limit at start, whatever it is given.*
- [x] **The Windows and Ubuntu walks of the `notify` 9 bump ran one commit before the one that
  landed** (`archive/plans/notify-9.md`). They walked `7a5331f`; what landed has the tree of
  `753fa8b` under `src-tauri`, which differs from it by two comments.
  *Kept 2026-11-30: no code differs.*
- [x] **`libc` 0.2.191 landed without a walk** (2026-11-30, Dependabot's bump from 0.2.189,
  `987cf1d`). The lockfile changed by the version and its checksum only. CI compiled it on Windows,
  macOS and Ubuntu, each of which has it in the build, and ran the tests. Two of them go through it:
  the macOS limit test, which calls `getrlimit` and `setrlimit`, and the watcher's path test on
  macOS and Ubuntu. The app was not run in a window on it: the walks of the `notify` 9 bump on the
  same day ran on 0.2.189. The owner waived the plan steps for this bump.
  *Kept 2026-11-30: `libc` only declares the system's C library, so what a bump can break is
  compilation, which CI did on each platform, and the layout of a structure, which those tests
  exercise on macOS and Ubuntu. The next walk of any change runs on it.*
- [x] **At the smallest window height, Settings' *Check now* starts out under the pinned *Done*
  row** (2026-11-30, the check that closed the *Check now* item, Windows VM, 1.9.4 at `26ce435`). At
  the minimum inner height of 320 px the Settings dialog is 240 px tall and scrolls inside, and its
  pinned *Done* row covers the button, so a click there lands on that row. One step of the wheel
  scrolls the button clear, and the click then works. Measured on Windows only; macOS and Linux
  share the page and the minimum.
  *Kept 2026-11-30: it takes a window dragged to its smallest height to see, and one scroll to
  pass.*
- [x] **`cookie` 0.18.3 landed without a walk** (2026-12-04, Dependabot's bump from 0.18.2,
  `f0c5832`, `archive/plans/dependabot-prs-31-33.md`). It fixes GHSA-8wcq-xq25-7fhm: nonces for
  private cookies could repeat in a process that forks. `cargo metadata` resolves `cookie` with no
  features on, so the private-cookie code the release changes is not compiled into the app. CI
  compiled and tested the lockfile on Windows, macOS and Ubuntu, and Release dry run 47275646549
  packaged it on all three. The app was not run in a window on it.
  *Kept 2026-12-04: the code the bump changes is not in the build.*
- [x] **The tokens of the shortened `drive-app/SKILL.md` are not counted** (2026-12-05,
  `archive/plans/drive-app-gotchas-file.md`, triage). With the gotchas moved to `gotchas.md` the
  file is 12,381 characters. After a compaction Claude Code re-attaches about the first 5,000 tokens
  of an invoked skill, about 20,000 characters (the owner's check of the Claude Code skills docs,
  2026-11-28). That the file fits is reasoned from its size, not measured.
  *Kept 2026-12-05: the file is 38% under the character estimate.*
- [x] **Whether a reference file stays with a session after a compaction is not known** (2026-12-05,
  `archive/plans/drive-app-gotchas-file.md`, triage). `.claude/skills/drive-app/gotchas.md` holds 25
  of the skill's gotchas. Whether Claude Code keeps a reference file a session read before a
  compaction was not looked up.
  *Kept 2026-12-05: `SKILL.md` says to read `gotchas.md` again after a compaction, which is safe
  either way.*
- [x] **A closed entry names the old place of a drive-app gotcha** (2026-12-05,
  `archive/plans/drive-app-gotchas-file.md`, triage). Under *Deferred*, *drive-app: that a reload
  clears page instrumentation is unmeasured* says the note is in `SKILL.md`, under *Instrumentation
  piles up*. That bullet is in `gotchas.md` since 2026-12-05.
  *Kept 2026-12-05: a closed entry records what was true when it closed.*
- [x] **`drive-app/SKILL.md` gives no check date for what a compaction keeps** (2026-12-05,
  `archive/plans/drive-app-gotchas-file.md`, triage), the change review's note. Under *Other
  gotchas* it says a compaction keeps only the start of a long skill, with no figure and no date.
  The figure and its date are in the entry above on the file's tokens.
  *Kept 2026-12-05: the reviewer judged it acceptable, and a stamp would cost another edit and
  review pass.*
- [x] **comrak 1.3.0 renders two edge cases differently** (2026-12-15, Dependabot's bump from 1.2.0,
  `176896f`, `archive/plans/dependabot-prs-34-35.md`). A list marker as the very last thing in a
  file, with no line ending after it (`1.` or `2)`), is an empty list item, where it was text. And
  `&#xE000;` gives that character, where it gave U+FFFD. Nothing else differed over 1,982 Markdown
  files and about 5.3 million generated documents.
  *Kept 2026-12-15: both are fixes in comrak.*
- [x] **comrak 1.3.0 and `serde_json` 1.0.157 landed without a walk** (2026-12-15, `176896f`,
  `archive/plans/dependabot-prs-34-35.md`). The bump also moves `dirs-sys` to `windows-sys` 0.101.
  The app was not run in a window on it; on macOS and Linux only CI's tests ran. comrak's faster
  parsing of link definitions with colliding hashes was not measured.
  *Kept 2026-12-15: the HTML is the same but for the entry above, the Windows calls `dirs-sys` makes
  are declared the same, and CI passed on all three platforms.*
- [x] **The Release workflow has not run on the newer `rust-toolchain` pin** (added 2026-12-15,
  `archive/plans/dependabot-prs-34-35.md`, triage). `release.yml` uses `d915a31` in its `build` job
  since `e01e838`. The action's own definition did not change, and `checks.yml` passed on the same
  pin on all three platforms.
  *Accepted 2026-12-15. The next Release dry run or tag closes this.*
  *Closed 2026-12-16: Release dry run 49587175747 on `0ddf6e1` passed on Windows, macOS and Ubuntu
  with the new pin, signing and the publish rehearsal included.*
- [x] **A test of the table guard misses one kind of padded row** (added 2026-12-15,
  `archive/plans/remove-description-list-guard.md`, triage; first noted 2026-11-30).
  `table_cost_never_undercounts_padding` would not count a padded row that ends in trailing
  whitespace. A weakness of the test: the guard itself was read not to undercount.
  *Accepted 2026-12-15. Reopen when `table_cost` or that test is next changed.*
  *Closed 2026-12-16: fixed in `c3602d4`. The cause was a closing pipe, not the whitespace: the test
  found padded cells by position, which missed every short row that ends in `|`. It now takes the
  cells a sample writes from comrak's total, and has two samples with a closing pipe. The guard
  undercounts none of them.*
- [x] **Options in shell commands are low in contrast in four themes** (2026-12-17,
  `archive/plans/libron-0.33-and-highlight-11.13.md`, triage). Since highlight.js 11.13.0 they take
  the theme's attribute colour: 4.4 in the two light Azure DevOps themes, 3.5 and 3.0 in Solarized
  dark and light. `TODO:` in a shell comment reads 2.8 to 4.3 in those and the two light GitHub themes.
  Properties in Python take the same colour as options, and calls in Python and Swift read 3.5 and
  3.0 in Solarized dark and light.
  *Kept 2026-12-17 under the ruling of 2026-09-11 to keep the upstream palettes faithful, in* Text
  contrast across the themes *above.*
- [x] **A tab dragged between two windows is unwalked under `windows-sys` 0.101** (added 2026-12-04,
  `archive/plans/dependabot-prs-31-33.md`, triage and the review after it). Only `hwnd_at` uses the
  crate, to find the window under the cursor when a tab is dropped; an answer of no window tears the
  tab off into a window of its own. The four declarations it uses (`POINT`, `WindowFromPoint`,
  `GetAncestor`, `GA_ROOT`) are unchanged in library, ABI, types and value between the registry
  sources of 0.61.2 and 0.101.0, and the `#[link]` attribute is the same on x86_64. The gates passed
  on Windows, CI on all three platforms, and Release dry run 47275646549 built it on Windows. The
  app was not run on it.
  *Accepted 2026-12-04. The next Windows walk of any change drags a tab from one window onto
  another, which closes this. Reopen sooner on a report from Windows of a tab dropped on another
  window opening in a window of its own.*
  *Closed 2026-12-17: on the Windows VM (Windows 11 26H2, WebView2 159, `be87390`) a tab dragged with
  the real mouse from one window onto another landed there, and no third window opened.*
- [x] **comrak 1.4.0 renders five edge cases differently** (2026-12-22, Dependabot's bump from
  1.3.0, `20d0768`, `archive/plans/dependabot-prs-36-37.md`). A code fence left open at the very end
  of a file, with no line ending after it, gets one. A NUL beside an emphasis or strikethrough mark
  counts as the replacement character. Front matter ends at the first `---` line after the opening
  one, even the very next line, and either `---` line may end in spaces or tabs. A title on the line
  below a link definition's address, with text after it, is no longer the title. A link is no longer
  made inside a link. Nothing else differed over 1,981 Markdown files and about 5.65 million
  generated documents.
  *Kept 2026-12-22: all five are fixes in comrak.*
- [x] **comrak 1.4.0 and `serde` 1.0.230 landed without a walk** (2026-12-22, `20d0768`,
  `archive/plans/dependabot-prs-36-37.md`). The app was not run in a window on them; on macOS and
  Linux only CI's tests ran. The serde change was read from its source diff, not measured.
  *Kept 2026-12-22: the HTML is the same but for the entry above, the serde diff changes nothing
  that is written or read, and CI passed on all three platforms.*
- [x] **Why `serde` 1.0.229 was yanked is not known** (2026-12-22, same plan). `main` and the
  released 1.9.7 locked it; it was yanked on crates.io on 2026-12-08 with no message, and the
  maintainer gave no reason. No Dependabot alert was open; no other advisory list was searched.
  *Kept 2026-12-22: `main` holds 1.0.230 since `20d0768`.*
- [x] **The lockfile and built bundle of `action-gh-release` 3.0.6 were not read** (2026-12-22,
  `2ee1f48`, same plan). Of its runtime dependencies `glob` moved from 14 to 15.
  *Kept 2026-12-22: Release dry run 50990987775 on `2ee1f48` ran the bundle, and its draft's files
  matched `dist/`.*
- [x] **Nine wording points in the instruction files, kept as written** (2026-12-23, the review of
  the session-notes sweep; the owner waived the plan file). Each is a reviewer's point about
  `CLAUDE.md`, the skills or the rule file, listed so a later review does not raise it again.
  - `CLAUDE.md` step 4 says "no feature branch" while step 7 says "for the push or PR".
  - The two session names in `drive-app/walks.md` carry a date but no OS or version.
  - The `squash-commits` skill has no rule for `docs:`, `ci:` or `chore:` commits, nor for a
    follow-up to a fix that is itself unpushed.
  - `CLAUDE.md` step 3 keeps the sentence "Checking the plan's counts and anchors yourself is not a
    pass."
  - The release-title ranking does not place an ordinary bug fix.
  - The `squash-commits` skill names no folder for the throwaway worktree.
  - `walks.md` says to search `docs/open-items.md` for `walk`, which matches many lines.
  - The squash rehearsal runs its gates on a tip that step 2 has shown identical to the old HEAD,
    and does not gate the commits in between.
  - The release skill does not restate the ask before a Dependabot merge; `CLAUDE.md` step 7
    covers it.

  *Kept 2026-12-23: step 7's "or PR" still describes how Dependabot's work lands. The others are
  wording with one sensible reading, or cases the owner's notes never covered.*
