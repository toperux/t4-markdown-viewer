# Open items — t4-markdown-viewer

## Context

Collected on 2026-09-11, after v1.5.9. Sources: a review of history since v1.5.0, CI and
GitHub state, and a smoke run of the debug build using the `drive-app` skill. Swept after
v1.6.5 and the full review of 2026-09-20, again on 2026-09-25 after the full review of
2026-09-25 and v1.6.8, and again on 2026-09-26 after that review's follow-up round closed
#37, #43, #44, #46, #47, #48 and the sidebar-after-restore item; the release-pipeline item
closed the same day. Nothing here blocks a release.

Tick an item as it closes, then move it with its notes to `closed-items.md`, under the same
section, so this file lists only what is still to do. Finished plans and reviews live in
`archive/plans/` and `archive/reviews/`.

## Needs a decision

- [ ] **The `ubuntu-22.04` runner — one choice for all three t4 repos** (added 2026-09-16).
  `checks.yml` (matrix) and `release.yml` (the bundle leg) pin it on purpose: the `.deb` links
  against the builder's glibc, so building on the oldest supported runner reaches the most
  distros. GitHub deprecates the image on 2026-09-17, which is a label warning, not a break; the
  first hard failure is the brownout on 2027-03-23 (then -03-30, -04-06, -04-13, each
  14:00–00:00 UTC), and it's unsupported on 2027-04-17 (`actions/runner-images#14254`). Options,
  unchanged from `archive/plans/ci-alignment.md`: bump to `ubuntu-24.04` (raises the glibc floor
  and quietly drops older distros), keep 22.04 via `container: ubuntu:22.04`, or `cargo-zigbuild`.
  If the Linux leg moves into a container, check rustfmt is in the image — `Format` runs on that
  leg only. Listed here because both `ci-alignment.md` and `ci-alignment-round-2.md` deferred it
  and are now archived, so it was invisible. t4-git-ui carries the same item in its
  `docs/plans/open-items.md` §K.
  *Snoozed by the owner 2026-09-24 until 2026-12-23, three months before the first brownout:
  not to be raised or offered before then.*

## Deferred

- [ ] **A diagram render stuck in a loop still freezes its window** (added 2026-09-26, third
  review; widened to every platform 2026-09-27, `archive/plans/mermaid-follow-ups.md`, Task
  3). A frame that stops answering — navigating itself away, or simply gone quiet — is now
  caught: a 30 s per-render timeout removes it and rebuilds a fresh one for
  what draws next, on every platform. But a render that instead spins forever inside the frame
  is not caught the same way where the frame shares the page's own process: measured on
  Windows, WebView2 gives the sandboxed frame no `iframe` target of its own
  (`Target.getTargets` shows none), so a spinning render still freezes the whole window;
  WebKitGTK and WKWebView are not measured but likely share the same architecture. No known
  cause makes mermaid spin rather than error or hang quietly — `maxTextSize`/`maxEdges` bound
  the work, and this is not observed in practice. Reopen when a real diagram is found to freeze
  a window on any platform.
- [ ] **A document with a diagram has its HTML parsed twice** (added 2026-09-26, third
  review). `warmDiagrams` parses the whole rendered HTML into a `<template>` to find the
  sources, and `renderDocument` parses it again for the page. Documents without a Mermaid
  block skip it. Negligible on ordinary files; on a multi-MB one, plausibly tens of ms per open
  and per save (unmeasured). Fix: Rust returns the sources beside `html` on `Document`.
  Reopen when a large diagram document feels slow to update on save.
- [ ] **`click` tooltips never show** (added 2026-09-27, `archive/plans/mermaid-follow-ups.md`
  review). A flowchart/class/state `click A "tip"` third argument is a tooltip mermaid attaches
  in `bindFunctions`, called on the SVG mermaid draws into the page — and, since Task 4 of
  `archive/plans/mermaid-pipeline.md`, a diagram draws inside its own frame and reaches the page
  only as an SVG string, so nothing ever calls it. Reopen when someone uses one.
- [ ] **A subframe navigating to the app's own page runs `stay`'s reload branch** (added
  2026-09-28, the Linux run). On WebKitGTK wry hands subframe navigations to `stay` with no
  way to tell them from the page's own (wry #1593; on macOS they reach the new-window handler
  instead, per the same issue), so a frame navigating itself to `tauri://localhost` queues a
  restore as a reload would. The only subframe is the sandboxed diagram frame, so this needs
  script running in it first — a mermaid bug past its sandbox. Worst case, plausibly, a reload
  loop. Fix: wry passing only main-frame navigations to the handler, as it does on WebView2, or
  telling it which frame (wry #1593, open). Reopen when wry ships that, or on any mermaid escape
  of its sandbox. A comment is drafted, not posted: `notes/wry-1593-comment.md`.
- [ ] **Diagrams are unproven on the macOS 13 floor** (added 2026-09-29, found after the Mermaid
  item closed). The app supports macOS 13 and up (`minimumSystemVersion` in
  `tauri.conf.json`), and the Mermaid item asked for a check on macOS 13's WKWebView, but it
  was closed on macOS 26.7 (`closed-items.md`). WKWebView uses the system WebKit, which Safari
  updates raise, so the worst case is a macOS 13 that never updated Safari past 16. If
  mermaid 11 or the sandboxed frame needs something newer, diagrams there stay as code blocks —
  reasoned from the versions; nothing is seen to fail. Check: install the release on macOS 13
  with Safari left at 16 (a UTM guest on Apple Silicon should do; untried) and open
  `examples/kitchen-sink.md` — the diagram draws, a click opens the overlay, and no second
  window opens. Reopen on a report from a macOS 13 user, before any
  mermaid bump (the release skill already holds 12.x back for this check), or when a macOS 13
  machine or VM is at hand.
  *Added 2026-11-13 (`archive/plans/document-zoom.md`, triage): document zoom is unmeasured
  there too. It rests on CSS `zoom` on the document, on `cqw` inside it (asked of the engine
  at run time, `probeCqw`), and on `caretRangeFromPoint`; all were measured on macOS 26 only.
  The same check covers it: zoom `examples/kitchen-sink.md` to 50% and 300% with the keys and
  see the column stay centred and the top line stay put.*
- [ ] **`.jsonc` isn't associated with the app on macOS** (added 2026-09-28, the Mac run,
  measured on the installed 1.7.1). Finder's *Open With* on a `.jsonc` doesn't list the app, and
  macOS offers no app for it at all. The bundle's `T4MarkdownViewer.Json` type lists `json` and
  `jsonc` as extensions but claims `public.json` as its content type; `.jsonc` has no system
  type (it reads as a `dyn.` one), so LaunchServices binds only `public.json`. That macOS
  ignores the extension list once a content type is given is reasoned, not measured. `.json`
  works, and so does `.jsonc` on Windows, deb and rpm. Fix: declare a `.jsonc` type of the
  app's own in the bundle — unknown whether `tauri.conf.json`'s file associations can express
  one. Reopen when someone asks, or with the next file-association work.

The next two came out of the session-restore walks (`archive/plans/session-restore.md`,
2026-10-08); the first is how the plan's rule plays out, the second is Linux X11 only.

- [ ] **A window maximized right after it first opens un-maximizes to the default size** (added
  2026-10-08, the session-restore walks, Windows and the Mac). The normal rectangle comes only from
  a sample of the window un-maximized; a new window maximized within about a second, before its
  first report, has none, so after a restart it un-maximizes to 1100×860 at the screen's corner. As
  the plan's rule says (maximized with no old frame: `normal: false`). Likely fix (reasoned): record
  each window's starting frame when it is first shown. Reopen on a report, or with the next session
  or frame work.
- [ ] **On Linux X11, un-maximizing a restored window keeps its size but not its place** (added
  2026-10-08, the session-restore walks on the Linux VM). A 900×700 window at 300,200, maximized,
  came back maximized through five relaunches and un-maximized to 900×700 at 67,32, the work area's
  corner. Windows and the Mac return exactly; Wayland can't place windows. Better than 1.7.3, which
  gave the default size there. Guess (unmeasured): the position set on the hidden window doesn't
  survive its being mapped already maximized under Mutter. Reopen with the tear-off placement work,
  or on a report.
- [ ] **Settings' *Check now* may sit out of reach below the dialog** (added 2026-10-08, the 1.7.3 →
  1.7.4 update walk on the Windows VM, 1920×1200). With the update dialog showing, the VM opened
  Settings › *Check now*, but the button sat below the bottom edge of the Settings dialog and a
  click there registered nothing (an empty status line); the offer came from the startup check
  instead. Seen once, with 1.7.3. Not known: whether the Settings content scrolls there, whether the
  update dialog on top hid it, or whether a default-size window shows it fine. The Mac's *Check now*
  worked. First step: reproduce on the Windows VM with and without the update dialog open, at the
  window's default size. Reopen with the next UI work, or on a report.
- [ ] **A size for the document font** (added 2026-10-09, `archive/plans/document-font.md`, ruling F3).
  Settings › *Document font* picks the family only; the size stays the theme's. The walks
  (2026-10-09) measured Libron's x-height at 0.53 of the font size: about Azure DevOps' own
  (0.50 Segoe UI on Windows), but 15% above Tufte's Palatino (0.46), so Tufte reads visibly
  larger in Libron and its intro wraps a line sooner on the Mac. All three walkers found it
  readable; kept by the owner. A fix to start from: `font-size-adjust` on `#content` set to the
  theme font's own x-height ratio (support on WebKitGTK unverified). Reopen if Libron or another
  chosen font reads too small or large at the themes' sizes, or on a report about Tufte.
  The reading width (`archive/plans/reading-width.md`) is 75ch of the document font (100ch in a wide
  window), so a size change keeps the line length and moves the edge with it.
  *Kept deferred by the owner 2026-10-24 (`archive/plans/real-deferred-items.md`, Q-E1): no one
  has asked, and all three walkers found it readable.*
  *Kept deferred by the owner 2026-11-13 (`archive/plans/document-zoom.md`, triage): document
  zoom now lets a reader make everything bigger or smaller, in every document and theme at
  once, so a reader's own taste is covered. What is left here is a correction of one font
  against one theme. Same trigger.*
- [ ] **The JSON viewer's memory and layout cost per chunk** (added 2026-10-10, the find walks,
  `archive/plans/find-in-document.md` Q5). Each 512 KB chunk costs 400-500 MB of webview memory on
  Windows, with find open or closed; 17 chunks of a 9.75 MB file reached 9.7 GB on an 8 GB VM,
  which then thrashed. One fold takes 2.1-2.4 s to the next frame at 409 000 text nodes (Linux)
  and 6-7 s on the fully loaded file (2.28 M nodes, the Mac), and leaving that tab ~6 s; find
  closed or open alike. First step: measure which part of a chunk's rendered HTML dominates
  (fold buttons, spans per value). Reopen on a report of a JSON file exhausting memory or
  freezing, or with the next JSON viewer work.
  *Narrowed 2026-10-25 (`archive/plans/real-deferred-items.md`, Part D): measured, the sibling
  rule behind the fold's `…` stopped style sharing; with it gone and commas and colons bare, 4
  chunks take 27 % less memory on Windows (−47 % style objects). Fold time is unchanged. Kept
  open by the owner for the rest of the memory cost and the fold time, same trigger.*
  *Added 2026-11-13 (`archive/plans/document-zoom.md`, triage): a change of the document's
  zoom re-lays the whole page out, so on a large JSON tab one step takes 1.1 s at 151 000
  nodes and 2.3 s at 302 000 (Linux, measured); a wheel turn or a pinch of several steps
  queues that much per step. Leaving such a tab after its level changed blocked the page
  about 2.3 s at 302 000 nodes, against 0.65 s on 1.8.11 at 377 000 with no zoom (Linux,
  measured; the cause, tearing down the zoomed tree, is reasoned). Same trigger.*
- [ ] **On the Mac, find doesn't paint one match in a list item holding a nested list** (added
  2026-10-11, the Mac's reading-width walk). In `walk.md`'s "A long item: lorem…", which holds
  a nested list, the match is counted and stepped to ("1 of 8"), and the page scrolls to it,
  but neither the match nor the current highlight is coloured; the other matches paint. The
  build before the reading width does the same, and it stays with the item's width rule off.
  Windows and Linux counted and stepped but weren't checked for that highlight's pixels. Cause
  unknown. First step: reproduce on all three, and compare the match range's client rects with
  a painted one's. Reopen with the next find work, or on a report.
- [ ] **On the Mac, a clicked image-viewer button keeps a focus ring** (added 2026-10-11, the Mac's
  centred-column walk). After a click on the image viewer's + or Fit, the button shows the blue
  ring meant for keyboard focus, and it stays. Seen through the Mac's WebDriver clicks only, on
  the new build only; Windows and Linux didn't report it. The change touched that toolbar's
  spacing, not its focus styles. First step: a real mouse click on the Mac, on this build and on
  1.8.0. Reopen with the next image viewer work, or on a report.
- [ ] **Older commit messages carry Claude trailers and session links** (added 2026-10-13,
  `archive/plans/rewrite-commit-messages.md`). 279 commits end in `Co-Authored-By: Claude`,
  13 in a `Claude-Session:` link. A rewrite was planned and its drafts reviewed, but shelved:
  GitHub keeps `refs/pull/N/head` for every pull request, and those keep 244 of the 284 old
  commits fetchable by hash, all 13 session commits included, so a rewrite can't take them off
  GitHub. Only GitHub Support can, by deleting PRs #3–#11 and running garbage collection.
  New commits are covered by `CLAUDE.md` → "Commit messages" and by `attribution` turned off in
  the user settings. Reopen if the old messages must leave GitHub: start with the Support
  request, then the plan.
  *Kept deferred by the owner 2026-10-24 (`archive/plans/real-deferred-items.md`, Q-F1): the
  cost is lost PR pages and new hashes for every old commit.*
- [ ] **On Linux, a launch can fail with no crash report** (added 2026-10-20, the walks of the
  restore target and XWayland freeze fixes, Linux VM). Twice in ~58 walk launches: a debug build
  on native Wayland lost its WebDriver session at 0.4 s ("page crash or hang"; `session.json`
  stopped after its first write), and a locally built AppImage on Wayland, no driver, never
  started a web process or a window. Each rerun was fine; no `/var/crash` report either time.
  Not the XWayland freeze, which still shows a first paint. Cause unknown; the second launch's
  own output wasn't captured. Next Linux walks log the app's output and process state for every
  launch. Reopen on a report of the app not opening on Linux, or a third sighting in a walk.

- [ ] **On GNOME, a torn-off window opens with the pointer on its title bar, not its tabs**
  (added 2026-10-25, `archive/plans/real-deferred-items.md`, triage). The new window's outer
  frame goes to the drop point less 140×24 CSS px, and GNOME's title bar is 37 px tall, so the
  pointer ends 13 px above the page (measured once on the Linux VM, through `drop_tab` itself:
  its pointer input was down). The Linux side of the macOS 32 pt item fixed in the same plan. A
  fix steps back by the source window's title bar too, which the page would have to report.
  Reopen on a report, or once the Linux VM can walk real drags again.

- [ ] **A `link` on a sequence diagram's `actor`, `entity`, `control` or `boundary` stops the
  diagram drawing** (added 2026-10-25, `archive/plans/real-deferred-items.md`, triage). mermaid
  11.17.2 throws "Cannot read properties of null (reading 'class')" (Chromium; WebKit: "null is
  not an object (evaluating 'l.class')"), and the error shows in place of the diagram (measured
  on all three). The drawn-symbol types all fail (Windows VM, 2026-10-25); a `link` on a
  participant, database, queue or collections works. Not checked: newer mermaid, or an upstream
  report. Reopen at the next mermaid update, to recheck.

- [ ] **Several files opened at once on a cold start get a window each** (added 2026-11-10,
  `archive/plans/cargo-group-bump-pr23.md`, triage). Selecting four documents in Explorer and
  pressing Enter with the app not running starts four processes: the first becomes the app, and
  the other three hand their file over and exit. Each handed-over file opens in a window of its
  own, so four windows with one tab each (Windows VM: five runs on 793f82a's tree, three on
  1.8.10; one app process and no file lost every time). A booting window holds one waiting
  payload and the first file has it, so `open_path` (`main.rs:1520-1556`) gives a later file a
  new window: the rule `a_file_opened_while_main_boots_with_a_payload_gets_a_new_window` tests,
  written for a restored session or a torn-off tab. Reasoned, not measured: with the app
  already up, the same files open as tabs in the running window (`open_mode` other than
  `window`); and macOS and Linux do the same on a cold start. A fix lets a booting window hold
  a list of payloads, and the page open them all. Reopen on a report, or at the next change to
  how a booting window receives its documents.

- [ ] **A relative file name does not open from the Linux AppImage** (added 2026-11-16,
  `archive/plans/appimage-child-environment.md`, the walk and triage). `<image> notes.md` in a
  terminal shows the empty screen with no message; with the app already running, the second
  start exits 0 and the window does not change. An absolute path works in both (measured on
  the released 1.9.1 and on the walk image, Ubuntu 26.04; file managers pass absolute paths).
  Older than the environment fix. Reasoned, not traced: the launcher starts the app in
  `<mount>/usr`, so the name is resolved there and not in the folder the user was in, which
  the launcher keeps in `OWD`. Needs a plan of its own. Reopen at the next change to how the
  AppImage starts, or on a report.

- [ ] **The Windows `drive-app` notes carry no "Proven on" stamp** (added 2026-11-28, the prompt
  audit's full read). `linux.md` and `macos.md` each open with the OS and app version their
  measured facts were taken on; `.claude/skills/drive-app/SKILL.md`, the Windows file, has none,
  so nothing tells a reader when its measured gotchas need re-checking. The Windows and WebView2
  versions those facts were measured on are not recorded, so the stamp cannot be added from
  memory. Reopen at the next Windows walk: add the stamp with that run's Windows, WebView2 and
  app versions.

- [ ] **drive-app: that a reload clears page instrumentation is unmeasured** (added 2026-11-28,
  the prompt audit's walk). `.claude/skills/drive-app/SKILL.md`, under *Instrumentation piles
  up*, says `location.reload()` clears the listeners and wrappers earlier `eval`s installed, and
  brings the window's tabs back. The tabs half is the skill's own measured note. The clearing
  half is reasoned from how a page reload works; it was not run in the app. Reopen at the next
  Windows walk: install a listener, reload, and check it is gone.

- [ ] **`drive-app/SKILL.md` is close to the size that survives a compaction** (added
  2026-11-28, the prompt audit's walk). The file is 19,843 characters. After a compaction Claude
  Code re-attaches about the first 5,000 tokens of an invoked skill, about 20,000 characters (the
  owner's check of the Claude Code skills docs, 2026-11-28). The file's token count is not
  measured, and text this dense with code can hold more tokens than that estimate allows. The
  rules that must survive (the VM rule, the settings backups, the `sendkeys.ps1` and NSIS rules)
  end within its first 14,500 characters; a cut would drop the last page-level gotchas. Reopen
  at the next edit that adds text to the file: count its tokens, or move *Other gotchas* into a
  reference file with a contents list.

- [ ] **The description-list size guard may no longer be needed, and its comments describe the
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
  whitespace; a weakness of the test, the guard itself was read not to undercount. When
  reopened the choice is to remove the guard or keep it and correct the comments. Reopen when
  the limits in `render.rs` are next touched, or at the next comrak bump.

- [ ] **On macOS, the folder watcher takes longer to re-aim under `notify` 9** (added 2026-11-30,
  `archive/plans/notify-9.md`, triage). Each expand or collapse in the sidebar builds the folder
  watcher anew (`set_watch`). On the Mac (macOS 26.7.1) with 41 folders watched, that took up to 48
  ms under 8.2.2 and up to 208 ms under 9.0.0 (the longest in each of two walks: 208 ms and 185 ms).
  Under 9.0.0 it was 56 to 69 ms on the Windows VM and 10 to 14 ms on the Ubuntu VM, with up to 41
  folders. Nothing visible is slow: the row opens first and the watcher follows. A file made in the
  folder within that time could be missed until the next change there (reasoned, not seen). How the
  time grows with more folders is not measured. Likely fix, seen in the source and not tried: hand
  `notify` every folder in one call (`update_paths`) where `watch.rs` calls `watch` once for each.
  Reopen on a report of a sidebar that is slow or stale on macOS, or at the next `notify` bump.

- [ ] **A lost burst of file events is not followed by a rescan** (added 2026-11-30,
  `archive/plans/notify-9.md`, triage). When the system drops events in a large burst, `notify` says
  so with a rescan signal, and the app does not act on it: on all three platforms, before the bump
  to 9 and after. Measured on Windows only: a burst of 20,000 files gave no such signal and no error
  under 8.2.2 or 9.0.0. Reopen on a report of a sidebar or a document left stale after a large
  change, such as a branch switch, or at the next `notify` bump.

## Accepted limits

Not bugs to fix; here so nobody rediscovers them. The three the 2026-09-12 review parked were
all lifted or retired on 2026-09-25 (`closed-items.md`). A limit the owner keeps with a reopen
trigger stays here until it reopens or lifts; one kept with no trigger moves to
`closed-items.md`, under *Accepted limits*. None is waiting for a ruling: each limit is ruled on
as it is found.

- [ ] **drive-app on macOS: a picker on a window not in front is untested** (added 2026-09-28,
  `archive/plans/drive-app-macos.md`). `macdialog.sh` finds the window holding the sheet and
  raises it before typing; only the case with that window already in front was measured. If
  the raise fails, the typed path could land in another window's page.
  *Accepted 2026-09-28. Reopen on the first walk that opens a picker from a window not in
  front.*
- [ ] **drive-app on macOS: no scripted check of the minimum window size** (added 2026-09-28,
  `archive/plans/drive-app-macos.md`). `wd.mjs raw POST /window/rect` ignores the minimum
  (measured: 200×150 physical px left 100×43 pt of content). Likely way in: a real corner drag
  with `macmouse.js drag`, as `drag-corner.ps1` does on Windows — untested.
  *Accepted 2026-09-28. Reopen when a change touches the minimum size or window sizing on
  macOS.*
- [ ] **Linux update checks off Debian are unwalked under updater 2.13** (added 2026-10-07,
  `archive/plans/tauri-2.12.md`). Updater 2.13 no longer points `SSL_CERT_FILE`/`SSL_CERT_DIR` at
  Debian's paths when they are unset (t4-git-ui's reading of the source). Debian and Ubuntu are
  unaffected (*Check now* passed on the Ubuntu VM); on Fedora, Arch and others the check might
  not verify GitHub's certificate, though rustls's platform verifier likely finds the system
  store (reasoned; nothing measured). The rpm means Fedora users exist.
  *Accepted 2026-10-07. Reopen on a report of a failing update check on a non-Debian
  distribution.*
- [ ] **Video and audio in documents are unwalked under tauri 2.12** (added 2026-10-07,
  `archive/plans/tauri-2.12.md`). Tauri 2.12 fixed malformed multi-range answers from the asset
  protocol (#15838), which media seeking can use; no fixture has video or audio, so none was
  played. An ordinary single-range request is not touched (reasoned from the release note).
  *Accepted 2026-10-07. Reopen on a report of video or audio in a document not playing or
  seeking.*
- [ ] **The AppImage fix is walked on Ubuntu 26.04 only** (added 2026-10-07,
  `archive/plans/tauri-cli-2.12.md`). The AppImage no longer bundles the build host's
  `libwayland-client` (linuxdeploy `07333c6`, and CI checks it stays out), which is what a recent
  Mesa failed on; other distributions with a recent Mesa (Fedora, Arch, …) are reasoned to be
  fixed the same way, not walked. The AppImage still bundles 22.04's `libwayland-cursor`, `-egl`
  and `-server`, harmless on 26.04 (measured) and shipped by t4-git-ui too.
  *Accepted 2026-10-07. Reopen on a report of the AppImage opening no window on any
  distribution.*
- [ ] **Right after *Reopen*, `session.json` can list the windows in the wrong order for a moment**
  (added 2026-10-08, the session-restore walks, the Mac). A copy taken about 0.3 s after *Reopen*
  had the last-used window first (`session.json` lists windows back to front, so the last-used one
  belongs last); 2.5 s later it was right. Only a crash in that moment brings the wrong window to
  the front at the next launch. Cause not traced.
  *Accepted 2026-10-08. Reopen on a report.*
- [ ] **With three or more windows, only the last-used one comes back on top** (added 2026-10-08,
  `archive/plans/session-restore.md`, ruling R4). The windows behind it stack in the order they
  finish loading, which becomes their saved order at the next quit. A full fix chains the hand-off
  from window to window.
  *Accepted 2026-10-08. Reopen on a report.*
- [ ] **A restored scroll position can be off, or pull back once, in two rare cases** (added
  2026-10-08, `archive/plans/session-restore.md`, ruling R7; reasoned, not walked). A window that
  grows taller while the saved spot is near the end of the document clamps the scroll with the
  height unchanged, so the hold stops early and that document may land a little off. And an overlay
  scrollbar (macOS, some GTK themes) dragged while an image lands in the same frame is pulled back
  once: the scrollbar-press stop sees only classic scrollbars.
  *Accepted 2026-10-08. Reopen on a report of a restored document landing off, or of a scroll pulled
  back.*
- [ ] **A restored un-maximized window's size at 200 % on Wayland is unwalked** (added 2026-10-08,
  `archive/plans/session-restore.md`). The VM's screen was too small at 200 %, so GNOME maximized
  the window each time. At 100 % the size round-trips on Wayland and X11, and at 200 % on X11 the
  window's size matched GTK's size times the scale (893×531 × 2 = 1786×1062); on Wayland, where the
  fix applies, it was not checked at 200 %.
  *Accepted 2026-10-08. Reopen on a report of a restored window changing size on a scaled Linux
  display.*
- [ ] **Un-maximize across two monitors is unwalked** (added 2026-10-08, the session-restore walks).
  Which monitor a maximized window comes back on, and when its old size is kept (rulings R1, R5, R6
  in `archive/plans/session-restore.md`: kept while it is on the monitor the window is maximized on,
  judged by the monitor it overlaps most; always on Wayland), and a monitor unplugged since the last
  run, are covered by unit tests only: every VM and the Mac had one display.
  *Accepted 2026-10-08. Reopen when a second display is at hand, or on a report.*
- [ ] **Find with a real IME or a Cyrillic layout is unwalked** (added 2026-10-10, the find
  change review). No walk machine has an IME. Windows checked with synthetic key events that an
  Enter confirming IME input (`isComposing`, keyCode 229) doesn't step, and with raw key codes
  that a Cyrillic Ctrl+F opens find while Ctrl+Shift+F (А) opens nothing; WebKit (Linux, the Mac)
  ran neither.
  *Accepted 2026-10-10. Reopen on a report from an IME or Cyrillic user, or when a machine with an
  IME is at hand.*
- [ ] **Diagrams on Windows depend on turning `IsolateSandboxedIframes` off** (added 2026-10-10,
  `archive/plans/diagram-frame-isolation.md`, ruling D3). An isolated sandboxed frame's requests
  to the app's files go unanswered (WebView2 154), though wry asks for every request source
  (`COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL`). The fix keeps the frame un-isolated
  with a browser argument; a WebView2 that drops the feature name, or turns isolation on some
  other way, breaks diagrams again. Not reported upstream.
  *Accepted 2026-10-10. Reopen if diagrams break on Windows again, if a WebView2 release drops
  the feature name, or when wry or WebView2 serves such frames.*
- [ ] **Typing lags in text fields on a huge page** (added 2026-10-10, the find walks,
  `archive/plans/find-in-document.md` Q4). On a fully loaded 9.3 MB JSON (2.28 M text nodes), the Mac
  freezes ~0.4-0.6 s when a typed edit empties a text field or types into an empty one: the find
  field and the sidebar filter alike, not when code empties it, and not on a normal page. Not
  find's code, `:has()` rules, the placeholder, or style and layout visible to JavaScript (each
  removed and measured); likely WebKit's or AppKit's own work (unverified). On Windows every
  keystroke costs ~0.2 s on a 519 000-element page: ~70 ms for any text field, ~100 ms more in
  the find field (cause unmeasured). Linux: none at 409 000 nodes.
  *Accepted 2026-10-10. Reopen on a report of typing lag on large documents.*
- [ ] **Wide content nested in a list sits off-centre** (added 2026-10-11,
  `archive/plans/reading-width-centred.md` M1). A table, diagram or picture wider than the reading column
  is centred on its own box, so inside a list item or quote it is centred on that item, shifted by
  half the indents: three levels deep, a pane-wide table sat 42 px right of centre at 1600 px
  (Windows, Linux; the Mac 91 px left against 7 right at 1512). In a narrow window its box can
  pass the pane by a few px, which `overflow-x: clip` on the document cuts (2 px measured); the
  page doesn't scroll sideways. A fix to start from: JavaScript that measures each nested block's
  indent and shifts it back, again on resize.
  *Accepted 2026-10-11. Reopen on a report of nested wide content looking off-centre or cut, or
  with the next layout work.*
  *Added 2026-11-13 (`archive/plans/document-zoom.md`, triage): zoomed to 300% in a 700 px
  window with the sidebar open, a table nested in a list passed the pane's edge by 2 px and
  was cut the same way (Linux, measured). Same trigger.*
- [ ] **A command in an unlabelled code block scrolls instead of wrapping** (added 2026-10-11,
  `archive/plans/reading-width-centred.md` M2). Only blocks in a shell language (`sh`, `bash`, `shell`,
  `zsh`, `fish`, `console`, `shellsession`, `powershell`, `ps1`, `pwsh`, `cmd`, `bat`, `batch`)
  wrap with a hanging indent; a bare fence or ` ```text ` scrolls like program code. Guessing
  from the text (a `$ ` prompt) would misfire on some program code.
  *Accepted 2026-10-11. Reopen on a report of commands in unlabelled blocks scrolling, or a
  request to wrap them.*
- [ ] **A full re-layout may be slightly slower on Windows** (added 2026-10-11, the
  centred-column walks). Timing a full re-layout against 1.8.0: Linux and the Mac within noise
  (README x30 225 → 230 ms and 109 → 114 ms; a ~10 MB JSON's first chunk 1030 → 1075 ms and
  274 → 277 ms); Windows a little slower in both run orders (README x30 ~200 → ~225 ms, JSON
  ~685 → ~730 ms), with a spread inside each run as large as the gap. Fold and unfold
  unchanged. Not isolated: likely the split command blocks and the centred wide content.
  *Accepted 2026-10-11. Reopen on a report of slowness on large documents.*
- [ ] **A very long command block's cost is unmeasured** (added 2026-10-11, the centred-column
  triage). Each shell block is rebuilt after highlighting, one element per line and one per
  hyphen; the walks used blocks of a few lines. A long ` ```console ` log gets thousands of extra
  elements. A fix to start from: split only blocks under a line count, and let longer ones
  scroll.
  *Accepted 2026-10-11. Reopen on a report of a slow page with a long log, or with the next
  performance work.*
- [ ] **A table column's floor is judged by character count** (added 2026-10-11,
  `archive/plans/table-cap.md`). A column gets its 12ch floor when a cell has more than 14 characters,
  standing in for "would this column wrap". Characters about 2ch wide, as in Chinese, Japanese
  or Korean, which can also break between any two, are undercounted: a column of 8-character
  phrases (about 16ch) gets no floor and could squeeze to a character a line in a crowded
  table. Reasoned, not measured; Latin text is unaffected. A fix to start from: count wide
  characters double, or measure the columns' real widths.
  *Accepted 2026-10-11. Reopen on a report of a squeezed column in CJK or other non-Latin text,
  or a request to support such documents.*
- [ ] **A table written in HTML gets no column floors** (added 2026-10-11,
  `archive/plans/table-cap.md`, ruling R2). With no `<th>` header row the floor class lands on a `<td>`
  the CSS doesn't match, and a `colspan` makes the floor check count columns wrong. Such a
  table is still capped at 100ch, its columns shrinking to their longest word. Markdown tables
  always have a header row and no spans.
  *Accepted 2026-10-11. Reopen on a report of a hand-written HTML table with squeezed
  columns.*
- [ ] **A gantt in a restored tab on Linux is drawn at the default window width** (added
  2026-10-11, the launch-gantt fix `94bb3e8`). Diagrams in the documents a window opens at
  launch are drawn before it shows; while hidden, WebKitGTK gives the page no width, so the
  window's outer width stands in. That is still tauri.conf's 1100 when the session brings the
  window back at a saved size (measured: restored at 1500, gantt 1100 wide, centred in the
  pane). Not blank, and the same as any gantt after a resize, which is not redrawn at the new
  width. Windows and macOS unmeasured.
  *Accepted 2026-10-11. Reopen if gantts start redrawing on resize, or on a report of a narrow
  restored gantt.*
- [ ] **A wheel over the tab strip as a document restores can leave it a line or two off**
  (added 2026-10-18, the tab-strip walks, Windows). The first notch of a wheel gesture can't be
  cancelled, and when it lands in the same millisecond the hold starts (9 of 10 runs), it scrolls
  the page before the hold listens: the page ended 19-37 px past its spot. Later notches are
  handled.
  *Accepted 2026-10-18. Reopen on a report of a restored document drifting after a wheel over
  the tabs.*
- [ ] **The strip's wheel test is unwalked at real fractional display scaling** (added
  2026-10-18, the tab-strip walks). It allows 1 px of slack for rounding. A probe on Windows set
  the strip to fractional widths 0.2 px apart at device scales 1, 1.25 and 1.5: a strip that
  fits never read as over. But emulated scaling keeps whole-pixel layout, so a real 125 % or
  150 % display, whose viewport is fractional, wasn't tried.
  *Accepted 2026-10-18. Reopen on a report of a plain wheel over a strip that fits doing nothing
  on a scaled display.*
- [ ] **Right after a reload or a switch, a document's saved spot reads 0 for a few
  milliseconds** (added 2026-10-19, `archive/plans/restore-banks-its-target.md`, triage 1). After
  the swap the new page sits at its top until its restore's first frame, and the scroll listener
  banks 0 on the incoming entry: 6-21 ms on the Mac, in every live reload and switch back; no
  report carried it (`session.json` stayed at 20000). A quit inside that gap would save 0
  (reasoned). Likely as old as the restore. A fix would set the hold's target before the frame.
  *Accepted 2026-10-19. Reopen on a report of a document reopening at its top.*
- [ ] **The XWayland freeze workaround isn't applied on a native Xorg session, or under XWayland
  without Wayland markers** (added 2026-10-20, `archive/plans/xwayland-freeze.md`, triage 1).
  `WEBKIT_DISABLE_DMABUF_RENDERER=1` is set only for X11 on a Wayland desktop, told by
  `WAYLAND_DISPLAY` or `XDG_SESSION_TYPE=wayland` (owner's Q1, option b). A native Xorg session
  is unmeasured (no Xorg session on the VM); an AppImage started on the Wayland desktop with
  both markers removed ran under XWayland, wasn't detected, and froze (1 run). Normal desktop
  launches carry the markers (reasoned). Wider: set it for any X11 (Xorg users pay ~+7-27
  points of web CPU while scrolling), or ask the X server whether it is XWayland (before any
  thread: a bigger change).
  *Accepted 2026-10-20. Reopen on a report of the Linux app freezing after its first paint.*
- [ ] **With Narrator in scan mode, Enter can move keyboard focus out of the page** (added
  2026-10-24, `archive/plans/real-deferred-items.md`, triage). Enter on a control sometimes left
  Windows focus on WebView2's inner "Chrome Legacy Window", and no key reached the page until
  focus was put back. Measured on the Windows VM: the theme button 3 of 5, an in-page link 4 of
  5, a sequence-diagram actor 2 of 5, so not the actor code. In all 15 tries the control got
  focus once before Narrator's click when it jumped (9 of 9) and twice when it didn't (6 of 6);
  a race inside Narrator is reasoned from that, not proven. A real mouse click never did it, and
  `appWindow.setFocus()` didn't recover it.
  *Accepted 2026-10-24. Reopen on a report, or when a WebView2 or Windows update changes
  Narrator's activation.*
- [ ] **A tab torn off onto a second monitor with other scaling is walked on Windows only**
  (added 2026-10-25, `archive/plans/real-deferred-items.md`, triage). The new window is clamped
  at the size it takes on the target monitor (its size × the target's scale / its own), and
  stepped back from the pointer at the target's scale. Walked on the Windows VM across 100 % and
  150 % monitors in both directions; macOS runs the same math (reasoned), with no two-monitor
  setup to walk it on. On GNOME under XWayland the app sees every monitor at the same scale
  (measured at 100 % and 200 %), so there the math never applies; the Linux VM walked two
  monitors at those scales and the window landed inside the target's work area.
  *Accepted 2026-10-25. Reopen on a report of a torn-off window landing wrong on a second
  monitor on macOS or Linux.*
- [ ] **On Linux, a press on a wide diagram's scrollbar is only weakly shown not to open the
  full-window view** (added 2026-10-25, `archive/plans/real-deferred-items.md`, triage). GTK's
  overlay scrollbar takes no layout space, so the box's bottom edge can't be told from the bar
  by position. A real press at the bottom 4 px opened nothing, and a drag there scrolled the box
  (0 → 17 px), which a drag on the drawing doesn't do (reasoned: the press hit the bar). Windows
  and macOS pass. If wrong, the view opens and Escape closes it.
  *Accepted 2026-10-25. Reopen on a report of the full-window view opening from a scrollbar
  press.*
- [ ] **On Linux, Orca still reads a sequence diagram's actor names twice** (added 2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). Each bottom actor box is `aria-hidden`, which
  fixes Narrator and VoiceOver (measured), but WebKitGTK builds the figure's text from all its
  drawn text regardless: Orca 50.2 still said "Bob Alice Alice Bob Hello Hi" (measured; the
  AT-SPI children were right). The same as before the fix, so nothing got worse.
  *Accepted 2026-10-25. Reopen on a WebKitGTK update that respects `aria-hidden` in a group's
  text, or on a report.*
- [ ] **On Linux, Orca doesn't say whose actor menu focus moved into** (added 2026-10-25,
  `archive/plans/real-deferred-items.md`, triage). Each menu is a group named "<actor>'s links";
  Narrator and VoiceOver say it on entry (measured), but Orca 50.2 says only "Home link"
  (measured; AT-SPI shows the named panel around the link). Orca seems not to announce a named
  panel on a focus change (reasoned).
  *Accepted 2026-10-25. Reopen on an Orca update that announces it, or on a report.*
- [ ] **On GNOME, a tab torn off onto a second monitor shows on the main one for a moment**
  (added 2026-10-25, `archive/plans/real-deferred-items.md`, triage). GNOME maps every new
  window on the main monitor whatever position was asked for; the app moves it again once the
  page shows it, about 16 ms after the map (measured roughly from X event times; no capture was
  fast enough to see whether it flashes).
  *Accepted 2026-10-25. Reopen on a report of a torn-off window flashing on the wrong monitor.*
- [ ] **After a tear-off, the source window once reported a 1102×862 page, not 1100×860** (added
  2026-10-25, `archive/plans/real-deferred-items.md`, triage). Seen once on the Windows VM in
  the two-monitor walk: `innerWidth`×`innerHeight` changed while its outer rect stayed 1116×899.
  Nothing in the tear-off change touches the source window; cause not traced.
  *Accepted 2026-10-25. Reopen on a report of a window changing size by itself.*
- [ ] **A zoom step with no text to hold lands a line or two off** (added 2026-11-13,
  `archive/plans/document-zoom.md`, triage). A change of the document's zoom keeps the line
  of text at the pointer (a wheel step) or at the top of the view (a key) where it was, to
  under 1 px (measured on all three). Where that point has no text, the page holds a point of
  the element there instead, and text re-wrapping around it moves the view: a step made from
  Settings (up to 4.2 px), under the tab switcher (up to 10.1 px over a tall table), on a
  heading's *Copy section* button (up to 6.6 px) or in a table's white space on Linux (up to
  6.4 px), all measured. The plan's bound is two lines of text.
  *Accepted 2026-11-13. Reopen on a report of the page jumping on a zoom step.*
- [ ] **On Linux, a burst of zoom steps on empty space creeps a few px** (added
  2026-11-13, `archive/plans/document-zoom.md`, the re-walk). With the pointer where there is
  no text (beside a heading's text, on its button), each step leaves the page about 0.4 px
  lower, always the same way: after four steps in and four out the heading ended 3 px
  (Linux) and 4 px (macOS) from its start, after eight and eight 2 to 5 px and 6 px; Windows
  ends at 0.00 (all measured). On text the same loss is made up by the next step (`zoomHeld`;
  worst 0.89 px over eight steps). Reasoned, not measured: WebKit rounds the page's scroll
  offset down, WebView2 to the nearest px. A fix to start from: round the scroll on that path.
  *Accepted 2026-11-13. Since the smooth pinch (2026-11-17,
  `archive/plans/smooth-pinch-macos.md`) macOS has no steps under the pointer left: a pinch
  there no longer steps, and a key holds the top of the view. Reopen on a report.*
- [ ] **A change of zoom just as a document is shown can land it off** (added 2026-11-13,
  `archive/plans/document-zoom.md`, triage). A level that changes in the frame or two between
  a document being drawn and its place being restored restores the old level's offset: 24 ms
  after a tab switch the line ended 28.5 px off (Windows, measured); at 146 ms and later it
  held to 0.5 px (macOS). It needs a step from another window, or a key within a frame of the
  switch. Seen beside it, on Windows: switching back to a document with pictures at a zoomed
  level, the page read 891 px off at 23 ms and was exact from 102 ms on, about once in three
  runs, on the build before the walk's fixes too and not at 100%; whether it shows on screen
  is unmeasured.
  *Accepted 2026-11-13. Reopen on a report of a document landing off, or flashing another
  place, after a tab switch while zoomed.*
  *2026-11-17 (`archive/plans/hidden-tab-place.md`, the walks): a page that leaves or is
  drawn again now banks what was at the top of its view, and the frame that puts it back
  goes by that when the level has changed since. Measured on macOS under a pinch, which
  changes the level on every frame: a save of the file in the middle of one lands within
  1.0 px (1.9.3: 32 to 267 px) and a switch of tabs within 1.4 px (93 to 640 px). The case
  above, a step from another window or a key within a frame of the switch, should be mended
  the same way (read in the code) and was not walked again; the 891 px reading on Windows
  was not looked for. Same trigger.*
- [ ] **A session offered on the empty panel keeps the old zoom's places** (added 2026-11-13,
  `archive/plans/document-zoom.md`, triage; reasoned, not walked). The tabs behind *Reopen*
  are not open in any window, so a change of level before the offer is taken doesn't scale
  their saved offsets, and they come back as far off as the two levels differ.
  *Accepted 2026-11-13. Reopen on a report of reopened tabs landing off after zooming.*
  *2026-11-17 (`archive/plans/hidden-tab-place.md`, triage): a tab that was in the
  background when its window last reported now carries the place it was left at in
  `session.json`, and is put back by it when the level differs (read in the code, not
  walked). The tab that was on screen then has none, and this limit stands for it.*
- [ ] **On Linux, a tab reopened after zoom steps once read as at its top** (added 2026-11-13,
  `archive/plans/document-zoom.md`, the walk). In the first walk, 3 of 7 tries of
  `Ctrl+Shift+T` after three steps, with a 3 MB JSON tab on screen, read scroll offset 0
  with the saved offset untouched; 0 of 91 tries since, on 1.8.11 and on the walk's build.
  Shown since: after the key the page is blocked while the JSON tab is torn down (2.3 s at
  302 000 nodes), the restore comes one frame later, and a reading taken at 2.0 s falls just
  before it, 10 of 10; a second later the page is on its line. Not explained: the first
  walk's tab had 151 000 nodes, where the block is 0.45 s.
  *Accepted 2026-11-13. Reopen on a report of a reopened tab at its top.*
- [ ] **Document zoom is unwalked with some real input devices** (added 2026-11-13,
  `archive/plans/document-zoom.md`, triage). Not tried: a real mouse wheel on a scaled
  Windows display; a touchpad pinch on Windows and Linux, which zooms wherever the webview
  reports it as `Ctrl`+wheel; and on macOS, by hand, a pinch in the full-window diagram view
  and `Control`+wheel (both pass with scripted events; the owner's hand tried the document
  and a picture).
  *Accepted 2026-11-13. Reopen on a report, or when the hardware is at hand.*
- [ ] **A reader's own theme that turns the reading width off may get a limit back when
  zoomed out** (added 2026-11-13, `archive/plans/document-zoom.md`, triage; reasoned, not
  run). `themes/README.md` turns the measure off with `100vw`; on Windows and macOS `vw`
  scales inside the zoomed document, so below 100% the column may stop short of the pane. No
  bundled theme sets a measure.
  *Accepted 2026-11-13. Reopen on a report from someone with a theme of their own.*
- [ ] **A few diagram labels sit a little off at 300%** (added 2026-11-13,
  `archive/plans/document-zoom.md`, Task 1c and the walk). A label anchored at its left edge
  sits up to 7.5 px left of its place on Linux and 2 px on Windows; a pie's label 1.3 px up
  or down on Windows, others about 1 px on Linux (measured). At 100% every label is where
  1.8.11 put it.
  *Accepted 2026-11-13. Reopen at the next mermaid update, or on a report.*
- [ ] **After an update, the old AppImage stays mounted until the new app exits** (added
  2026-11-16, `archive/plans/appimage-child-environment.md`, the walk). The restarted app's FUSE
  process inherits the descriptor the AppImage runtime keeps open on its mount (fd 1023), so
  the old mount, its FUSE process and the deleted old image file stay for as long as the new
  app runs: 6 of 6 update runs on Ubuntu 26.04 (measured). One old image per update, gone
  when the app closes. Reasoned, not measured: Tauri's own restart passes the same
  descriptors, so 1.9.1 and older did this too wherever their restart worked. A fix to start
  from: close the inherited descriptors in the process the restart starts.
  *Accepted 2026-11-14. Reopen on a report of leftover mounts or disk use after an update, or
  at the next change to the restart code.*
- [ ] **The AppImage's environment fix is walked on Ubuntu 26.04 only** (added 2026-11-16,
  `archive/plans/appimage-child-environment.md`, triage). The restart after an update and a link's
  start were walked on Ubuntu 26.04.1, under Xvfb and by the owner's hand on GNOME. Other
  distros are reasoned. One step rests on Ubuntu's form of the launcher: a started program's
  `XDG_DATA_DIRS` loses the `/usr/share` the launcher's hook puts right behind the mount's
  entries, and another bundler version could put it elsewhere, leaving it in the list.
  *Accepted 2026-11-16. Reopen on a report from another distro of the AppImage not coming
  back after an update, or of a link not opening.*
- [ ] **Inside an AppImage, the restart after an update is the app's own copy of Tauri's**
  (added 2026-11-16, `archive/plans/appimage-child-environment.md`, triage). The
  `RunEvent::Exit` arm in `main.rs` does what Tauri would do next (`cleanup_before_exit`,
  start the image, exit),
  with the host's environment. It copies six lines of Tauri 2.12.7 (`app.rs:1452-1454`,
  `process.rs:83-88`). One path does not reach it: if `request_exit` fails, Tauri restarts
  by itself with the AppImage's environment (`app.rs:623-627`), and the app does not come
  back on Ubuntu 26.04, as before the fix (read, not seen).
  *Accepted 2026-11-16. Reopen at every Tauri bump, to read the arm against Tauri's restart.*
- [ ] **What a started program gains on Wayland from getting `GDK_BACKEND` back is reasoned**
  (added 2026-11-16, `archive/plans/appimage-child-environment.md`, triage). Inside an AppImage the
  app sets `GDK_BACKEND=x11`, and on a Wayland desktop `WEBKIT_DISABLE_DMABUF_RENDERER=1`,
  for itself; a program it starts now gets both as they were before. The walk ran on X11 and
  shows only that the program no longer has them (measured). That a GTK browser then runs on
  Wayland itself, not under XWayland, is reasoned.
  *Accepted 2026-11-16. Reopen on a report from a Wayland desktop of a browser opened by a
  link looking or behaving wrong.*
- [ ] **Three link launchers are unwalked on Linux** (added 2026-11-16,
  `archive/plans/appimage-child-environment.md`, triage). A link tries `xdg-open`, `gio open`,
  `gnome-open` and `kde-open` in turn, with `wslview` first under WSL. The first two are
  walked. The other three get the same environment (reasoned) and were not run.
  *Accepted 2026-11-16. Reopen on a report of a link not opening on a desktop without
  `xdg-open` and `gio`.*
- [ ] **A `GTK_THEME` of the user's own does not reach a program the AppImage starts** (added
  2026-11-16, `archive/plans/appimage-child-environment.md`, triage). The launcher's hook overwrites
  the variable and keeps no record of what it held, so the app drops it for a started
  program, which then takes the desktop's theme. Only someone who sets `GTK_THEME` in the
  shell and starts the AppImage from it would see a link's browser in the desktop's theme,
  not theirs (reasoned).
  *Accepted 2026-11-16. Reopen on a report.*
- [ ] **Links from a `.deb` or `.rpm` install are walked on a debug build only** (added
  2026-11-16, `archive/plans/appimage-child-environment.md`, triage). Every Linux install now starts
  the link's launcher itself and waits for it; outside an AppImage the environment is passed
  on untouched. A debug build stands in for the two packages, and neither was installed for
  the walk.
  *Accepted 2026-11-16. Reopen on a report of a link not opening from a `.deb` or `.rpm`
  install.*
- [ ] **On Windows, a Ctrl- or Shift-click on a "back to top" link does nothing** (added
  2026-11-16, `archive/plans/dependabot-prs-24-26.md`, the walk). A `#` or `#top` link in a
  document with no heading of that name is left to the webview, and a plain click scrolls to
  the top. With Ctrl or Shift held, the opener plugin's page script takes it for a web link
  (the page's address is `http://tauri.localhost`), cancels it and calls a command the page
  has had no permission for since the link fix (`2458584`): nothing visible, and an uncaught
  "opener.open_url not allowed" in the console (measured). On 1.9.1 the same click opened a
  browser tab at `http://tauri.localhost/#top`, a page that does not exist (measured). macOS
  and Linux use `tauri://localhost`, which the script ignores (read). Ways to start from:
  the app scrolls to the top itself for that link, or the script is turned off
  (`open_js_links_on_click(false)`; what the webview then does with the click is unknown).
  *Accepted 2026-11-16. Reopen on a report, or at the next change to link handling.*
- [ ] **On macOS, a link the system cannot open shows a raw error** (added 2026-11-16,
  `archive/plans/dependabot-prs-24-26.md`, triage). Since `open` 5.4.5 the app waits for
  `/usr/bin/open` and shows its failure as a toast, `Launcher "/usr/bin/open" "--" "<url>"
  failed with ExitStatus(unix_wait_status(256))`, where it showed nothing (worked out from
  the crate's source, not seen). It needs a web, mail or phone link with no program to take
  it; on the owner's Mac each has one (Skype takes `tel:`), so the walk could not reach it.
  *Accepted 2026-11-16. Reopen on a report of that message.*
- [ ] **The Linux AppImage is unwalked with `open` 5.4.5** (added 2026-11-16,
  `archive/plans/dependabot-prs-24-26.md`, triage). The bump was walked on a debug build: a
  link runs the same code there, the three launchers the AppImage walk used are built exactly
  as before, and the two new ones (`kde-open6`, `kde-open5`) come after them (read in the
  source). An AppImage of its own would have needed a build from a `walk/*` branch.
  *Accepted 2026-11-16. Reopen on a report of a link not opening from the AppImage.*
- [ ] **notify 8.2.2's deadlock fix on Windows is out of a walk's reach** (added 2026-11-16,
  `archive/plans/dependabot-prs-24-26.md`, triage). The fix is in how a watch is stopped
  (notify #1051); upstream needed twelve threads in a tight loop for 20 to 50 s to hit the
  race. The walk showed the ordinary path: twenty rounds of folders expanded, tabs opened,
  links followed and closed, every step shown within 67 ms, live reload in about 0.2 s, and
  the process at 23 threads and 536 to 538 handles at all five readings (measured). The
  deadlock would show as a folder that never lists or a document that never loads.
  *Accepted 2026-11-16. Reopen on a report from Windows of a folder that never lists or a
  document that never loads.*
- [ ] **On macOS, a pinch on a large document re-arranges the page when the fingers lift**
  (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, the walks and triage). A document
  of more than 2 600 elements, about three READMEs, is scaled as a picture while the fingers
  move and laid out once when they lift. Outside a band of levels the picture is not what the
  level lays out: the reading column switches between its two widths (at 86% in a 1100 px
  window, at 119% in a 1512 px one), text stops shrinking under 9 px (its own limit below), and from
  about 160% the pane limits the column. One paragraph came out 1.33 to 1.87 times wider or
  0.8 times narrower, with other line breaks, and the page stood still for 0.17 to 0.45 s
  (measured). Smaller documents get the real zoom on every frame and do not change.
  *Accepted 2026-11-17. Reopen on a report, or if it bothers the owner in use.*
- [ ] **On macOS, a large document is a picture while it is pinched** (added 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, triage). Until the fingers lift it keeps the line
  breaks it had, is cut at the pane's sides on a spread, and has empty space around it on a
  squeeze. The owner called it smooth and its text sharp; a still picture of it looks
  slightly soft.
  *Accepted 2026-11-17. Reopen on a report.*
- [ ] **On macOS, at a large document's top or end the text under the fingers shifts when
  they lift** (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, the walks). Where the
  page cannot scroll far enough to hold the point (its top on a squeeze, its end, a document
  shorter than the view), the picture is kept where the layout will leave the text, by an
  estimate that takes everything to scale evenly. Where it doesn't, the text moves: 7 to
  35 px at the top of the small documents, −9 and 36 px at the README's end, 13 to 71 px on
  a squeeze from 300% to 50% a view or two down (measured, before small documents went
  live); more is possible on a hard squeeze from a high level (reasoned). Before the
  estimate the same pinches jumped 200 to 458 px.
  *Accepted 2026-11-17. Reopen on a report of a page jumping at the end of a pinch.*
- [ ] **On macOS, a live pinch is not always 60 frames a second** (added 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, the walk). The real zoom on every frame costs a
  layout: spreads on the README ran at a median frame of 17 ms, squeezes to 50% at 23 to
  25 ms with 20 to 60% of frames within 25 ms, the worst frame 57 ms (measured). By the
  owner's hand the README is "Smooth, nothing changes"; at two and three times its length a
  live pinch is "Slightly rough", at four "Too rough", which set the limit of 2 600 elements.
  *Accepted 2026-11-17. Reopen on a report, or if it bothers the owner in use.*
- [ ] **On macOS, a document near the limit can go over to the picture in the middle of a
  pinch** (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, the walk). A live frame
  whose zoom takes over 33 ms twice in a row, or over 100 ms once, sends that pinch over to
  the scaled page, which then re-arranges when the fingers lift. On the README three times
  over, 6 of the owner's 37 pinches did; one frame of 196 ms was seen at the change on four
  times over (measured). Nothing is remembered, so the next pinch starts live again.
  *Accepted 2026-11-17. Reopen on a report of a pinch that stutters and then re-arranges.*
- [ ] **On macOS, a pinch that slid at a page's end and then went over can jump when it
  ends** (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, change review of the mix;
  reasoned, not seen). A live pinch at a page's end cannot hold its point, which slides; if
  that pinch then goes over to the scaled page and the fingers turn back, the picture scales
  about the pointer's first height and the end puts the point back there. Likewise where a
  reload or a switch of tabs lost the held point before the pinch went over.
  *Accepted 2026-11-17. Reopen on a report of a jump at the end of a pinch near a page's
  end.*
- [ ] **On macOS, a pinch on a fully loaded 10 MB JSON file stalls** (added 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, the trial). Over a second at its start (699 ms to
  make the layer, 545 ms for the first frame) and 6.9 to 7.7 s at its end, as one zoom step
  costs there (7.9 s, all measured). A real pinch may break into several, each with its own
  end (reasoned).
  *Accepted 2026-11-17. Same trigger as the cost of a zoom step on a large JSON tab
  (*Deferred*).*
- [ ] **On macOS, the last sliver of a pinch may be dropped** (added 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, change review; reasoned). A pinch's last wheel event
  comes after `gestureend`. If WebKit sends the two in separate tasks, a frame already asked
  for can end the pinch between them, and that event (0.1 to 16 px of the fingers) is
  dropped. In the walk's script both came in one task.
  *Accepted 2026-11-17. Reopen on a report of a pinch ending short of the fingers.*
- [ ] **A reader's own theme that changes the padding above the text misleads a pinch at a
  page's ends** (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, change review;
  reasoned). The estimate that keeps a scaled page where the layout will leave it reads the
  root's `--content-pad`, as the zoom's own padding does. No bundled theme changes it.
  *Accepted 2026-11-17. Reopen on a report from a reader with their own theme.*
- [ ] **On macOS, a page heavy with diagrams is pinched as a picture sooner than it need be**
  (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, review of the mix; reasoned). The
  limit counts elements, and every node of a diagram's drawing is one, though it costs
  little layout. A page of long paragraphs and few elements errs the other way, and the
  33 ms rule is for that.
  *Accepted 2026-11-17. Reopen on a report.*
- [ ] **The memory a scaled page takes on the GPU's side was not measured** (added
  2026-11-17, `archive/plans/smooth-pinch-macos.md`, the trial). The processes' own memory
  showed no rise (the GPU process 55 to 59 MB, the page's 838 to 949 MB with no trend); what
  the layer holds on the GPU's side cannot be read. The owner saw no blank areas on the
  README thirty times over.
  *Accepted 2026-11-17. Reopen on a report of blank areas or memory pressure while pinching
  a large document.*
- [ ] **The smooth pinch was measured on one Mac** (added 2026-11-17,
  `archive/plans/smooth-pinch-macos.md`, triage). Every number, and the two limits that come
  from them (2 600 elements, 33 ms), are from the owner's MacBookPro18,3. On a slower Mac
  the 33 ms rule still answers, since it is timed as the pinch runs; a document under the
  limit that does not keep up pays a few slow frames at the start of every pinch.
  *Accepted 2026-11-17. Reopen on a report from another Mac, or when an older one is at
  hand.*
- [ ] **Windows and Linux were not walked after the last change to the pinch** (added
  2026-11-17, `archive/plans/smooth-pinch-macos.md`, triage). Both walked the first build:
  a level off the ladder loads, the keys step from it, the wheel still steps (Windows beside
  a build of 1.9.2, Linux not). The mix then added an argument and two lines to
  `showDocZoom`, which every platform runs; both are inert with no pinch on (read by two
  reviewers).
  *Accepted 2026-11-17. Reopen on a report of the document zoom misbehaving on Windows or
  Linux.*
- [ ] **A reload in the middle of a pinch, with the pointer between two blocks, was not
  reached** (added 2026-11-17, `archive/plans/smooth-pinch-macos.md`, the walk). The guard
  that drops a pinch's held point when the page is rendered again is there for a held node
  that is `#content` itself, which a reload does not remove. No point on the test documents
  gives that node, so the guard is checked by reading only; the other reload and switch
  cases were walked.
  *Accepted 2026-11-17. Reopen on a report of a page running away during a pinch after a
  save.*
- [ ] **On macOS and Linux, text stops shrinking when a document is zoomed far out** (added
  2026-11-17, `archive/plans/zoom-text-floor.md`; first kept on 2026-11-13 as *WebKit doesn't
  draw body text smaller than 9 px*, `closed-items.md`, when it was known at 50% alone).
  WebKit draws no text under 9 px on screen whose size at 100% is 9 px or more, while
  pictures, spacing and the column go on shrinking. In the four Azure DevOps themes, the
  default among them, body text stops below 64% and a code block below 73% (measured on the
  Mac; at 50% the letters are 1.29 times what the level says), tables and code in a line
  between, footnote marks and code inside footnotes from 77% to 88% (worked out). In the
  other eleven bundled themes, whose text is larger, body text stops below 56% (54% in
  Tufte). Linux has it at 50% and Windows has none (measured in the document zoom's trial;
  Chromium applies its rule before the zoom). No public setting lifts it and no stylesheet
  steps round it. WebKit changed the rule on 2026-08-04 (`006da4a5c5bd`, bug 319939,
  `318509@main`: the floor is multiplied by the zoom when zooming out), which had not
  reached a release branch by 2026-11-17 (`safari-7625`, `webkitglib/2.54`). Turned down by
  the owner: a lowest level of 75% on these two platforms; a rebuild of the zoom under the
  floor; and WebKit's private `WKPreferencesSetDoubleValueForKeyForTesting`, which may lift
  the floor on macOS (read, not tried; the plan has the trial, T1 to T5, ready).
  *Accepted 2026-11-17: the engine's own rule, already changed upstream. Reopen when macOS
  or Safari on the owner's Mac, or WebKitGTK on the Linux VM, has had an update: measure one
  line of body text at 50% against its width at 100%, and close this if it is half. Or at
  the next change to the document zoom.*
- [ ] **A file that changed while its tab was away comes back by the scaled offset** (added
  2026-11-17, `archive/plans/hidden-tab-place.md`, the walks and triage). A tab that leaves
  the screen banks what was at the top of its view and is put back by it after a change of
  level. If the file was edited meanwhile, what is now at that place in the page does not
  pass for what was banked, and the page lands where 1.9.3 puts it, the offset times the
  ratio of the levels (measured on all three platforms: a paragraph added or removed above,
  with the place on text and on a picture; no error).
  *Accepted 2026-11-17. Reopen on a report of a tab landing off after its file changed and
  the zoom with it.*
- [ ] **A banked place can pass for another in two rare shapes of page** (added 2026-11-17,
  `archive/plans/hidden-tab-place.md`, review and triage; reasoned, not seen). A place on an
  element with no source lines above it, a diagram's figure and its drawing or a wide
  table's scroll box, is told from another by its name and count of children alone. After
  its file gains a paragraph above, two such blocks next to each other are taken one for the
  other, and the page lands a block off. On a JSON page, which has no source lines at all,
  the same holds for any element; a place on text there goes by the text.
  *Accepted 2026-11-17. Reopen on a report of a tab landing on the wrong diagram or table
  after its file changed.*
- [ ] **Two rare JSON pages after *more* come back by the scaled offset** (added 2026-11-17,
  `archive/plans/hidden-tab-place.md`, review; read in `json.rs`, not measured). One whose
  cut fell after bare text (white space before a comma, a token the viewer does not know),
  and one that a render at the larger extent no longer folds: there the page left and the
  page drawn again are not the same tree. Every JSON page walked was followed to the px,
  below the splice too.
  *Accepted 2026-11-17. Reopen on a report of a JSON tab landing off after *more* and a
  change of zoom.*
- [ ] **A key's steps to a high level can end about a line off** (added 2026-11-17,
  `archive/plans/hidden-tab-place.md`, the re-walk; the same on 1.9.3). Each rung takes a
  fresh hit test at the top of the view, and a line that has changed height can hand over to
  its neighbour: from 100% to 300%, six of six places ended 68 to 142 px off on Linux
  (measured). One change in one go, and a tab that was away, hold the line.
  *Accepted 2026-11-17. Reopen on a report of the page creeping when zooming in by the keys.*
- [ ] **On macOS, a tab switched to in the middle of a scaled pinch is drawn once at the old
  page's scale** (added 2026-11-17, `archive/plans/hidden-tab-place.md`, the walk; the same
  on 1.9.3). On a document of over 2 600 elements a pinch scales the page with a transform
  until the fingers lift; a tab that arrives meanwhile has its first frame under it (a mark
  38 000 to 118 000 px off in that frame) and is right once the pinch ends (0.4 to 5.6 px,
  measured).
  *Accepted 2026-11-17. Reopen on a report of a tab flashing another place when switched to
  during a pinch.*
- [ ] **A tab torn off into a new window lands 33 px off** (added 2026-11-17,
  `archive/plans/hidden-tab-place.md`, the walks; the same on 1.9.3). A window with one tab
  has no tab strip, so its bar is shorter and the same offset shows the page 33 px lower
  (measured on Windows and macOS).
  *Accepted 2026-11-17. Reopen on a report, or at the next change to how a torn-off tab is
  placed.*
- [ ] **On macOS, a reopened tab once read 26 px off after a change of level** (added
  2026-11-17, `archive/plans/hidden-tab-place.md`, the walk; on 1.9.3 too). The first place
  of a close and reopen, once on each build, and 0 on every repeat. Not traced.
  *Accepted 2026-11-17. Reopen on a report of a reopened tab landing a line off.*
- [ ] **On Windows, some carets have no box, and the app's handling of them is unwalked**
  (added 2026-11-17, `archive/plans/hidden-tab-place.md`, the re-walk). WebView2 gives a
  caret a box of all zeros at the very end of a text whose line ends there and at the
  newline of a code block's line: 72 offsets on the README at 150%, on 1.9.3 too (measured).
  The hit test at the top of the view never returned one in the walks (0 of 1 478). If it
  does, the box of the character before is taken, as on WebKit, where that is measured to be
  the caret's own; on WebView2 it is reasoned.
  *Accepted 2026-11-17. Reopen on a report from Windows of the page jumping on a zoom step.*
- [ ] **Leaving a fully loaded 10 MB JSON tab takes up to half a second longer** (added
  2026-11-17, `archive/plans/hidden-tab-place.md`, the walks and rulings 4 and 5). Banking
  what is at the top of the view costs a hit test and a walk up the tree as a page leaves:
  under 3 ms on the README and on it thirty times over (all three platforms). On a 10 MB
  JSON loaded to its end, 5 to 41 ms at a median on macOS, and a real switch away 0.3 to
  0.55 s longer than 1.9.3's 0.75 to 1.38 s (a spread of 0.3 s between runs); on Linux, on
  another file with one array of 350 001 records, about 0.6 s longer, with a first call of
  0.5 to 6 s. The walk up the tree was then changed to count back through the siblings,
  which measured the same on macOS and on a made-up list on Linux; the Linux file was not
  loaded again (the VM ran out of memory), so its cost since is unmeasured. Turned down by
  the owner: banking no place above a size.
  *Accepted 2026-11-17. Same trigger as the JSON viewer's memory and layout cost per chunk
  (*Deferred*), or a report of a slow switch away from a large JSON document.*
- [ ] **The first leave after a large JSON is first shown takes 22 to 47 ms** (added
  2026-11-17, `archive/plans/hidden-tab-place.md`, the walks). The first hit test on the
  10 MB JSON's first chunk: 44 to 47 ms on Windows, 22 ms on Linux, 10 ms at most on macOS,
  once; under 1 ms after (measured; that it is the hit test and not the walk is reasoned
  from the later runs).
  *Accepted 2026-11-17. Same trigger as the entry above.*
- [ ] **On macOS, the app may come back behind other windows after an update** (added 2026-11-30,
  `archive/plans/comrak-1.2-and-tauri-patches.md`, triage). Since Tauri 2.12.7, `app.restart()`
  on macOS starts the new copy with `open -n -g`; `-g` is new and means "not to the front". So
  after an update is installed (`update.rs`) the relaunched app may open behind other windows
  (reasoned from Tauri's source). Not run: it needs a published update, so no walk reaches it.
  The restart runs in the copy being replaced, so the first update that can show it is one
  installed by a release that carries this Tauri (reasoned).
  *Accepted 2026-11-30. Reopen at the first update a Mac installs from a release that carries
  Tauri 2.12.7: check whether the app comes to the front.*
- [ ] **The release skill's recount rule fires on a crate coming or going, not on everything the
  licence table depends on** (added 2026-11-30, `archive/plans/comrak-features-and-licence-list.md`,
  triage). The rule in `.claude/skills/release/SKILL.md` asks for a recount of the Rust table in
  `src-tauri/THIRD-PARTY-LICENSES.md` when a `name =` line is added to or gone from `Cargo.lock`.
  It misses a bump that changes a crate's `license` string and nothing else. It also fires for a
  crate that only macOS or Linux reaches, which the Windows count does not see; that costs a
  recount that finds nothing.
  *Accepted 2026-11-30. Reopen if a recount finds the table wrong again.*
- [ ] **Past the watcher's budget, a folder goes unwatched without a word** (added 2026-11-30,
  `archive/plans/notify-9.md`, triage). On macOS `notify` 9 refuses a folder once the process
  watches more folders than its open-file limit divided by twelve, counted across every watcher, and
  `watch.rs` skips a refused folder silently, as it does on every platform. With the app's own raise
  the limit read 12,544 on macOS 26.7.1, a budget of 1,045. A new watcher is built before the old
  one is dropped, so one window's sidebar reaches the budget at about 520 folders expanded at once
  (reasoned from the count, not run).
  *Accepted 2026-11-30. Reopen on a report of a sidebar folder or a document that stops refreshing.*
- [ ] **On macOS, programs the app starts inherit its raised open-file limit** (added 2026-11-30,
  `archive/plans/notify-9.md`, triage): `open` for a clicked link, and the restart after an update.
  A link was walked on macOS 26.7.1 by a scripted click and reached the default browser. A real
  mouse click could not be made, as the app would not come to the front, and the restart after an
  update was not walked.
  *Accepted 2026-11-30. Reopen if a link or the restart after an update fails on macOS.*
- [ ] **Parts of `notify` 9 were read, not run** (added 2026-11-30, `archive/plans/notify-9.md`,
  triage): the overflow path on Windows, the unmount event on Linux, the event-id filter on macOS,
  and the up to 0.5 s a watcher's stop can take there, which falls on the event loop when a window
  closes (closing a second window on the Mac answered in 0.06 s). Its upgrade guide was not read. A
  panic in the watcher's thread would end the release app (`panic = "abort"`); none is known to be
  reachable.
  *Accepted 2026-11-30. Reopen at the next `notify` bump, or on a crash or a hang tied to file
  watching.*
- [ ] **The updater's `tempfile` is built against `getrandom` 0.4.3** (added 2026-11-30,
  `archive/plans/notify-9.md`, triage), where it was 0.3.4 before the `notify` 9 lockfile. No walk
  reaches the updater: it needs a published update.
  *Accepted 2026-11-30. Reopen if an update fails to download or install from a version built with
  that lockfile.*
- [ ] **The open-file limit on macOS is measured on 26.7.1 only** (added 2026-11-30,
  `archive/plans/notify-9.md`, triage). Started at a limit of 256, a process read 2,560 once it
  watched files through `notify`, and the app with its own raise to 10,240 read 12,544: something
  adds 2,304. No crate in the build was found to call `setrlimit`, which points at the system's own
  code, but it was not traced. macOS 13 to 25 were not walked. The app's raise is there so that it
  does not depend on that lift.
  *Accepted 2026-11-30. Reopen on a report of a stale sidebar from an older macOS, or when the macOS
  13 check under* Deferred *is next done.*
- [ ] **The watcher's path test may prove flaky** (added 2026-11-30, `archive/plans/notify-9.md`,
  triage). `a_save_is_reported_under_the_canonical_path` waits on real file events, with ten tries.
  It has passed three CI runs on each platform and six runs on the owner's PC.
  *Accepted 2026-11-30. Reopen on its first failure in CI that no change explains; loosening or
  dropping it is then the owner's call.*
