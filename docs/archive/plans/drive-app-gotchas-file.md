# drive-app: scope the NSIS rule and move the gotchas to a reference file Plan

> **Status (2026-12-05): done.** Planned and reviewed (four passes, the last with no findings).
> Built on the owner's go as `f1ed209` and `85c4f27`, with no departure from the steps, and reviewed
> (one pass, no findings). The four checks under *Verification* passed on Windows 11. Triaged on
> 2026-12-05: nothing to fix or defer; four limits accepted with no trigger (`closed-items.md` ›
> *Accepted limits*). No item awaits a ruling.

**Goal:** make the NSIS rule in the drive-app skill say whom it protects and why, and get
`SKILL.md` back under the size Claude Code re-attaches after a compaction.

**Spec:** the owner's rulings of 2026-12-05, on findings 3 and 4 of that day's prompt audit.

- The NSIS rule exists to stop a session installing a test build on the owner's PC, the machine
  that holds the main session. The test peers may take an install. On the PC, an installer is
  tested in Windows Sandbox.
- The size item in `docs/open-items.md` (*`drive-app/SKILL.md` is close to the size that survives
  a compaction*) is settled by its second option: move *Other gotchas* into a reference file with
  a contents list. The rules that must survive stay in `SKILL.md`.

## Findings (measured 2026-12-05 on Windows 11, `main` at `65b88f9`)

- `.claude/skills/drive-app/SKILL.md` is 19,988 characters, 20,074 bytes and 329 lines, LF only, and ends with one
  newline.
  Its token count is not measured.
- *Other gotchas* is lines 195–329: 27 bullets. Two of them are rules the open item names as
  must-survive: *Real OS keystrokes* (239–250, the `sendkeys.ps1` refusal) and the NSIS rule
  (251). The other two must-survive rules, the VM rule and the settings backups, are in section 1
  and do not move.
- The NSIS rule reads "**Never install a local NSIS build on the host.** Use Windows Sandbox." It
  dates from 2026-09-26 (`15a4a2a`); the VM rule at line 57 dates from 2026-11-28 (`90794c1`). It
  gives no reason.
- The reason, read 2026-12-05. The installer: in tauri-cli 2.12.1's NSIS template, the version
  `release.yml` pins (`crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi` at tag
  `tauri-cli-v2.12.1`, fetched with `gh api`), the uninstall key is
  `…\Uninstall\${PRODUCTNAME}` (line 67) and a per-user install goes to
  `$LOCALAPPDATA\${PRODUCTNAME}` (line 515); the bundle identifier is in neither. That is the
  repository's file at the tag, not the published crate, and a local build uses whichever
  tauri-cli is installed, so the skill's line carries the version it was read at. So a local
  build installs over the installed viewer whatever identifier it was built with. The
  uninstaller: `src-tauri/windows/hooks.nsi` removes the *Open with* values of seven extensions
  (78–84), the `Applications` key, the `RegisteredApplications` value and `Software\T4MarkdownViewer`
  (86–88), and `%APPDATA%\t4-markdown-viewer` when the user asks to delete application data and
  it is not an update (96–100).
- Four places in `SKILL.md` point at the section that moves: the intro ("the page-level gotchas
  below"), the *Sections* line, the `drag-corner.ps1` entry ("see *Window size* below") and step 1
  of *5. Clean up* ("see *Other gotchas*"). The `sendkeys.ps1` entry's "see *Real OS keystrokes*
  below" stays true.
- `linux.md` and `macos.md` cite only "Section 3 of `SKILL.md`". Neither names a Windows gotcha.
  No script names `SKILL.md` or a gotcha. Outside `docs/archive/`, only `docs/open-items.md:214-224`
  and closed entries in `docs/closed-items.md` mention the file.
- Built in memory from these edits: `SKILL.md` comes to 12,381 characters and 221 lines,
  `gotchas.md` to 9,236 characters and 136 lines. The 26 bullets other than the NSIS rule are
  unchanged, word for word and in order: 25 in `gotchas.md`, one in `SKILL.md`.

## Known and not known

- **Not measured:** the token count of the new `SKILL.md`. At 12,381 characters it has 38% less
  text than the 20,000-character estimate of 5,000 tokens; that it fits is reasoned, not counted.
- **Not known:** whether Claude Code keeps a reference file a session read before a compaction.
  The new pointer therefore says to read `gotchas.md` again after one.
- **A cost the owner accepted with option B:** a gotcha in `gotchas.md` is seen only once the
  session opens that file.
- **A closed entry will name the old place:** `docs/closed-items.md:1002-1011` cites `SKILL.md`
  "under *Instrumentation piles up*", a bullet that moves. It stays as written: a closed entry
  records what was true when it closed.
- **Peers:** the Windows VM, Linux VM and Mac sessions read the skill from their own checkouts,
  so they see the change only after a push and a pull.

## Task 1: the NSIS rule

File: `.claude/skills/drive-app/SKILL.md`, line 251. Replace

```
- **Never install a local NSIS build on the host.** Use Windows Sandbox.
```

with

```
- **Never install a local NSIS build on the owner's PC.** The installer takes
  its folder and uninstall entry from the product name, not the identifier, so
  it installs over the owner's viewer whatever identifier it is built with
  (tauri-cli 2.12.1's template, read 2026-12-05). Uninstalling it then removes
  the viewer's *Open with* entries and, if asked to delete application data,
  the folder with its settings, session and themes. On the PC, test an
  installer in Windows Sandbox. The Windows VM may take the install.
```

Commit: `docs: say why the NSIS rule holds, and that it is for the owner's PC`

## Task 2: move the gotchas

**Step 1.** Create `.claude/skills/drive-app/gotchas.md`. It opens with

```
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
```

then one blank line, then lines 197–238 and 252–329 of `SKILL.md` as it is at `65b88f9`, before
Task 1, unchanged and in order (25 bullets, with their blank lines). After Task 1 the second run
sits six lines lower, at 258–335. The file ends with one newline. The one cross-reference inside them, "see *A reload comes
back…* above" under *Instrumentation piles up*, stays true: both bullets move.

**Step 2.** In `SKILL.md`, replace everything from `## Other gotchas` to the end of the file with

```
## Other gotchas

The rest are in `gotchas.md` in this folder. Read it before driving, and again
after a compaction. The two below stay in this file because breaking either
does harm outside the app, and a compaction keeps only the start of a long
skill.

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
```

*Real OS keystrokes* is lines 239–250, which Task 1 does not move, unchanged. The NSIS rule is Task 1's text. The file
ends with one newline.

**Step 3.** Fix the four pointers in `SKILL.md`.

**Edit 1.** Replace

```
`macos.md` — step 3 and the page-level gotchas below (JSON documents, keyboard
scrolling, `#content`, `state.themes`, timing a render, one call at a time)
apply to all three.
```

with

```
`macos.md` — step 3 and the page-level gotchas in `gotchas.md` (JSON
documents, keyboard scrolling, `#content`, `state.themes`, timing a render,
one call at a time) apply to all three.
```

**Edit 2.** Replace

```
5. Clean up · Other gotchas (from there to the end of the file).
```

with

```
5. Clean up · Other gotchas (two here; the rest are in `gotchas.md`).
```

**Edit 3.** Replace

```
  size left. The only way to test a minimum size — see *Window size* below.
```

with

```
  size left. The only way to test a minimum size — see *Window size* in
  `gotchas.md`.
```

**Edit 4.** Replace

```
   as a crash in WebView2's crash streak (see *Other gotchas*).
```

with

```
   as a crash in WebView2's crash streak (see `gotchas.md`).
```

**Step 4.** In `docs/open-items.md`, take the item at lines 214–224 out of `## Deferred`, with the
blank line after it, so one blank line is left between its neighbours. Add it to
`docs/closed-items.md` at the end of `## Deferred`, ticked, with its notes and this closing note:

```
  *Closed 2026-12-05: the owner chose the move. The gotchas are in
  `.claude/skills/drive-app/gotchas.md`, which has a contents list; `SKILL.md` is 12,381
  characters and keeps the four rules that must survive. Its tokens are still not counted: at
  that size it is reasoned to fit, not measured.*
```

Commit: `docs: move the drive-app gotchas into a reference file`

## Task 3: file the plan

Once the change review loop and the triage are done, move this file to
`docs/archive/plans/drive-app-gotchas-file.md` and add a status block under its title: the date,
that it was executed, the ids of the two commits above, any deviation from these steps, and any
item the triage left open.

Commit: `docs: file the drive-app gotchas plan`

## Verification

No code changes, so no `cargo test` run. After Task 2, and before Task 3:

1. Lines 197–238 and 252–329 of `SKILL.md` at `65b88f9` are the end of `gotchas.md`, and lines
   239–250 are in the new `SKILL.md`, each as one unbroken run, compared by script against
   `git show 65b88f9:.claude/skills/drive-app/SKILL.md`.
2. `SKILL.md` is 12,381 characters and 221 lines, `gotchas.md` 9,236 and 136 (lines counted as
   newlines); both are LF only, checked by counting CR bytes.
3. No pointer is left dangling: a search of `.claude/skills/drive-app/` for `below`,
   `Other gotchas` and `gotchas.md`, each hit read.
4. After Task 2, `git diff --stat 65b88f9` lists four files: `SKILL.md`, `gotchas.md`,
   `docs/open-items.md` and `docs/closed-items.md`. After Task 3 it lists a fifth, the plan under
   `docs/archive/plans/`.

## Out of scope

- Counting the tokens of `SKILL.md`.
- Rewording, reordering or re-measuring any gotcha other than the NSIS rule.
- `linux.md`, `macos.md` and the scripts.
- The findings in vendor files (ponytail, graphify).
