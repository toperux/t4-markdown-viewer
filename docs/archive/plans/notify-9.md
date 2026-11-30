# notify 9 Plan

> **Status (2026-11-30): done.** Planned and reviewed (five passes, the last with no findings);
> rulings 1 to 3 all A, and ruling 4 A after the walks. Built on the owner's go as `a60bbc3` and
> `7a5331f`, and reviewed (one pass, no findings). **One departure from Task 1:** the editor's Rust
> tooling rewrote `Cargo.lock` as soon as `Cargo.toml` changed (`14 7`, not the rehearsed lockfile),
> so on the owner's ruling both lockfiles were written in a worktree outside the repo folder and
> copied in together with their `Cargo.toml`. The ids then matched the rehearsal (`2af57dc8…` and
> `8bc77976…`) and the recount gave 312. CI passed on the walk branch at `7a5331f` (run
> 46369078055), the first compile of the macOS code. The Windows VM and the Ubuntu VM passed S1 to
> S7 on `7a5331f`. **The Mac did not bear out the finding that the ninth folder is refused.** M0
> (`0a5fa83`, 8.2.2) and M1 (`a60bbc3`, 9.0.0 without the raise), each started at a soft limit of
> 256, both watched 41 folders with nothing refused. An experiment there showed why: a process
> started at 256 reads 2,560 once it watches files through `notify` (macOS 26.7.1; what raises it
> was not traced), so the budget was 213 folders, not 21. The reading of `notify`'s source stands;
> the figure it started from did not. The owner ruled to keep the raise, as insurance against a
> macOS that does not lift the limit by itself, since only 26.7.1 is measured. The comments were
> reworded to say so (`753fa8b`, three review passes, the last with no findings; CI run
> 46381263879), and the Mac then passed S1 to S7 on `753fa8b`, with the app's limit read as 12,544
> before and after. Triaged on 2026-11-30: one fix, a rule in the release skill for writing a redone
> bump's lockfile (`ef15381`, three review passes); two deferrals and six limits accepted with a
> trigger (`open-items.md`); three accepted with none (`closed-items.md`). Squashed with the tree
> unchanged and landed as `a27f64d` and `ef15381`; CI passed on `main` (run 46385796548). Dependabot
> closed pull request #29 by itself. The *Findings* and the tasks below are as written before the
> walks.


**Goal:** take `notify` 9.0.0, the crate behind live reload and the sidebar's refresh, without
losing either on macOS.

- `notify` 8.2.2 → 9.0.0, with `notify-types` 2.1.0 → 2.3.1 and the new `xxhash-rust` 0.8.21
  that follow it.
- On macOS the app raises its own limit on open files at start, because 9.0.0 refuses to watch
  more folders than that limit allows, and the default for an app there is low.
- The licence list gains a row for `xxhash-rust`.

**Spec:** the entry "`notify` 9 is held back" in `docs/open-items.md` (*Deferred*), taken up
on the owner's word of 2026-11-30; Dependabot's pull request #29; and the release skill's rule
for a bump that needs changes of its own: it is redone locally as a `chore:` commit naming the
pull request.

## Findings (2026-11-30)

Four sub-agents read 9.0.0 against 8.2.2, one each for macOS, Linux, Windows and the public
API with its dependencies, each told how `watch.rs` and its three callers use the crate. The
main session checked their main claims against the source. What follows says of each point
whether it was *measured*, *read* or *reasoned*. Measured means on the owner's PC (Windows 11,
rustc 1.99.0) in a throwaway worktree of `main` at `0a5fa83`, unless a machine is named.

### How the app uses notify

- `notify::recommended_watcher` with a closure, then `watch(dir, RecursiveMode::NonRecursive)`
  for each folder. Only folders are watched, never files, never recursively (`watch.rs`).
- A folder that `watch` refuses is skipped without a word, as long as one was accepted. If
  none was, there is no watcher.
- Three callers in `main.rs`: `watch_files` (the folders of a window's open files and of their
  pictures),
  `watch_folders` (the sidebar's root and every expanded folder) and the theme watcher (two
  folders, one for the app). The first two exist once per window.
- `watch_files` tells its files by comparing an event's path with each file's canonical path
  for equality. So how the watcher spells a path matters.
- A window's watcher is built anew on every navigation. The new one is built first and the
  old one dropped when it is put in place (`set_watch`), so for a moment both exist.

### macOS: a budget of folders, and the app can exceed it

- 9.0.0 keeps a count of the folders watched by every FSEvents watcher in the process, and
  refuses a `watch` (`ErrorKind::MaxFilesWatch`) that would take the count past the soft
  limit on open files divided by twelve (*read by the main session*: `fsevent.rs`,
  `reserve_roots` and `fsevents_path_budget`; its own docs say "21 for a soft limit of 256").
- Why it does so (*read*, its comment and docs): past about a tenth of that limit FSEvents
  closes file descriptor 0, which the process owns, and unrelated file calls then fail. The
  docs call the budget "a precaution based on observed behavior, not a limit documented by
  Apple". Whether macOS does this is **not verified here**.
- 8.2.2 has no such count (*read*). So if that is true, the app as shipped can already be
  hurt past about 25 folders, with no sign of why.
- The limit on the owner's Mac (*measured there*, macOS 26.7.1): `launchctl limit maxfiles`
  gives a soft limit of 256 and a hard one of "unlimited"; `kern.maxfilesperproc` is 61440.
  That an app started from Finder inherits the 256 is from knowledge, not measured on a
  running app. The shell of the Claude session there has 1,048,576, so an app started from
  that shell does **not** show the problem unless it is started under `ulimit -n 256`.
- Nothing raises the limit: not the app, and not `tao`, `tauri`, `wry` or `tokio` (*grep of
  their sources for `setrlimit`*).
- What the app watches: one folder for each folder its open files or their pictures sit in,
  the sidebar's root and each expanded folder, and two theme folders. One window with one
  document, and a sidebar with ten folders expanded, is at least 1 + 11 + 2 = 14. While the
  sidebar's watcher is rebuilt its 11 count twice: 25, past the 21. By the same sum the
  ninth folder expanded is the first to go unwatched: 3 + 9 + 10 = 22 (*reasoned from the
  code; M1 and S4 in Task 3 are its first run*).
- What the user would see: nothing. The refused folder is skipped, so that part of the
  sidebar stops refreshing. If a watcher's first folder is refused and none is accepted,
  that window loses live reload.
- A refused `watch` leaves the watcher's earlier folders working (*read*). A dropped
  watcher's folders leave the count at once (*read*).

Also on macOS, all *read* and none blocking:

- A watcher that is rebuilt replays what happened in the gap, where 8.2.2 lost it.
- A watched folder that is itself renamed or deleted now sends one event with its own path.
  The sidebar would refresh once; an open file's comparison cannot match a folder.
- An event older than the moment `watch` was called is dropped. A change made in the same
  few milliseconds as the `watch` could go unseen (*reasoned*).
- The stop of a watcher no longer spins waiting for its run loop; it can instead wait up to
  0.5 s in a rare race (*read; not timed*). A watcher that is replaced is dropped off the
  main thread (`set_watch`, from an async command). One that goes with its window is dropped
  on the event loop (`WindowEvent::Destroyed`), so there the wait would hold the app still.

### Windows: measured the same in both versions

A throwaway test watched a canonical (`\\?\C:\…`) folder the way `watch.rs` does, under 8.2.2
and then 9.0.0:

| What | 8.2.2 | 9.0.0 |
| --- | --- | --- |
| A file written | `Create(Any)`, `Modify(Any)`; the path equals the file's canonical path | `Create(File)`, `Modify(Any)`; the same path |
| A save by rename over the file | 5 events, the last `Modify(Name(To))` with the file's canonical path | the same 5 |
| 20,000 files created in a row | 40,000 events, no rescan, no error | 46,524 events, no rescan, no error |
| A write after that burst | reported | reported |
| 2,000 times: make a watcher, watch, drop | 416 ms | 334 ms |

- So the paths are spelled as before, which is what `watch_files` leans on.
- *Read, not reproduced:* 8.2.2 stops watching a folder for good when Windows reports that
  its buffer overflowed, and 9.0.0 carries on and sends a "rescan" event the app does not act
  on. The buffer is 64 KB where it was 16 KB. The 20,000-file run overflowed neither.
- *Read:* 9.0.0 picks the separator of an event's path from the watched path: a path with
  only `/` gets `/` throughout. The app's canonical paths have only `\`. The theme folders
  are not canonicalized, but their events are used only as a signal (`app.js` ignores the
  payload of `themes-changed`).
- *Read:* the share flags and the change filter of the folder handle are unchanged, so a
  watched folder can still be renamed or deleted by the user. Its deletion now sends one
  event for the folder itself.

### Linux: read, nothing found

- The same inotify mask, the same event kinds, and the event path is still the watched path
  joined with the name (*read*). No new system call; Ubuntu 22.04 is enough.
- New: an unmount sends one `Remove` event for the watched folder.
- The loop has more code that could panic than before, on paths this app's calls do not take
  (*reasoned*: they need one inode watched under two names). The release build has
  `panic = "abort"`, so a panic in the watcher's thread, on any platform, would end the app
  and not only the watching.

### The API and the defaults

- The app's calls compile as they are (*measured*: clippy is clean and the tests pass).
- No default drops an event the app listens for: the new mask of event kinds lets
  `Create`, `Modify` and `Remove` through, and `Any` and `Other` always (*read*).
- `watch` still returns its errors directly; none moved to the event channel (*read*).
- 9.0.0 asks for Rust 1.91. CI builds with stable; the Mac, the Windows VM and the Ubuntu VM
  all have 1.99.0 (*measured on each*).
- The upgrade guide the changelog points to is not in the crate and was not read; the
  changelog down to 9.0.0-rc.2 was.

### The bump, rehearsed

`notify = "9"` in `Cargo.toml`, then `cargo update -p notify --precise 9.0.0`:

- `Cargo.lock`: `git diff --numstat` gives `18 11`, and the file's git blob id is
  `2af57dc8d9fb770a3662fab29c75b7845dca28e0`. That is byte for byte the lockfile on Dependabot's
  branch for #29. `notify` and `notify-types` move, `xxhash-rust` 0.8.21 comes in, and no
  other version changes. Six crates that stay are pointed at another version of something
  they depend on, both versions being in the lockfile already: `errno`, `gio-sys`, `rustix`,
  `rustls-platform-verifier`, `tempfile` and `winapi-util` now take `windows-sys` 0.61.2
  where they took 0.52.0, and `tempfile` takes `getrandom` 0.4.3 where it took 0.3.4. The
  `windows-sys` change is Windows only; `tempfile`'s `getrandom` is every platform, and
  `tempfile` is in the release build through the updater.
- The same command with `--offline` is **not** the same: it also moved `glib`, `gio-sys`,
  `glib-sys`, `glib-macros`, `cfg-expr` and `system-deps` (`40 33`). So this one runs online.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit 0.
  `cargo test --workspace --locked`: the 218 tests pass.
- Crates in the build, counted as the licence list says: Windows 312 → 312 (`xxhash-rust`
  in, `windows-sys` 0.52.0 out), Linux 384 → 385, macOS 317 → 318.
- Features: the only crate that stays and gets other features is `windows-sys` 0.61.2 on
  Windows, which gains `Win32_System_Diagnostics` and `Win32_System_Diagnostics_Debug`
  (*measured*: resolved features before and after on three targets). Together with the six
  crates above, that is everything outside `notify` that is built differently.

### The limit raise, rehearsed as far as Windows can

- The code of Task 1 was written into the worktree: `cargo fmt --check` and clippy pass.
  That checks its formatting only: it is `#[cfg(target_os = "macos")]`, so **it has never been
  compiled**. Its first compile is the macOS leg of CI in Task 3.
- `libc` has no `OPEN_MAX` for Apple targets (*read*, `libc-0.2.189`, the version in the
  lockfile), so the function carries the number itself. `rlimit`, `rlim_t` (`u64`),
  `getrlimit`, `setrlimit` and `RLIMIT_NOFILE` are there (*read*).
- Making `libc` a direct dependency on macOS adds one line to `Cargo.lock`, `"libc",` in the
  app's own entry: blob id `8bc779764662e7ee5ef4031f05427295c725e78e`.
- With the hard limit "unlimited", the raise sets the soft limit to 10,240, and the budget
  becomes 853 folders (*reasoned*).

### A test for the path, rehearsed

The test of ruling 3 (Task 1 gives it) passed six runs out of six on Windows under 9.0.0, in
0.5 s each. On macOS and Linux its first run is CI in Task 3.

### The licence list

- `xxhash-rust` is under `BSL-1.0`, the Boost Software License (*read*, its `Cargo.toml`).
  `notify` needs it for its polling watcher, which the app never starts, but the crate is
  compiled in.
- The list has no such row. By its "Regenerating" rule the string is its own row.
- On Windows the total stays 312: the `MIT OR Apache-2.0` row goes from 195 to 194
  (`windows-sys` 0.52.0 leaves) and `BSL-1.0` enters with 1 (*measured*).
- The licence asks for its text with copies of the source, and says so does not apply to
  machine code (*from knowledge of the licence's text, not read here*).
- The file's line of direct dependencies stays as it is: it lists the Windows build, and
  `libc` becomes direct on macOS only. The README's sentence that every crate is
  permissively licensed stays true.

## Global constraints

- No dependency changes but these: `notify` to exactly 9.0.0 with what follows it (two crates,
  and the six that the lockfile points at another version of `windows-sys` or `getrandom`:
  *The bump, rehearsed*), and `libc` made a direct dependency on macOS at the version already
  in the lockfile.
- Pull request #29 is not touched: no comment, no close, no push to its branch.
- No push, workflow run, pull request action or branch delete without the owner's go at that
  moment. No AI attribution.
- The walks run on the peers (the Mac, the Windows VM, the Ubuntu VM), never on the host PC,
  from a pushed `walk/notify-9` branch, each in a worktree under `.claude/worktrees/`, driven
  as the drive-app skill says, with `config.json` and `session.json` backed up and restored.
  Briefs go through the relay session and are addressed so that no machine forwards them on.
- Dependabot's weekly run is expected about 2026-12-03 (its scheduled pull requests have been
  opened on Thursdays near 18:55 UTC; `dependabot.yml` names no day) and may rewrite #29.
  `--precise 9.0.0` and the blob ids keep this change on what was measured.

## Rulings

Each was put to the owner, one at a time. 1 to 3 are ruled below, with the options not taken
kept as the record of what was offered. 4 is asked after the walks, because it rests on what
they show.

### 1. How much to walk. Ruled A (2026-11-30)

The release skill asks for the owner's ruling when the shipped Rust build changes. Here every
platform's watcher is rewritten, and only real file events show what it does.

- **A. All three platforms, and on the Mac two more runs first:** the many-folders step on
  `main` as it is (does today's app misbehave?) and on the bump without the raise (does the
  step fail as predicted, so that it proves the raise?).
- **B. All three platforms, without the two extra Mac runs.** Saves two builds on the Mac.
  The raise is then shown to work, but not to be what makes the difference.
- **C. The Mac only**, with CI for the others. Windows was measured here by a test; Linux
  was only read.

Ruled A: all three platforms, and M0 and M1 on the Mac first.

### 2. How the app gets under the budget on macOS. Ruled A (2026-11-30)

- **A. Raise the open-file limit at start**, to 10,240, which makes the budget 853 folders.
  About thirty lines, macOS only. Every program the app starts there (a link's `open`, the
  restart after an update) inherits the higher limit; both are the system's own tools.
- **B. Watch the sidebar's root recursively**, so that the whole tree is one folder to the
  budget. It changes what is watched on every platform: every change anywhere under the
  root wakes the watcher, a large tree included, and the code that lists what to watch is
  rewritten.
- **C. Drop the old watcher before building the new one**, and nothing else. The count is
  then never doubled, but the budget stays 21: a sidebar with nineteen folders expanded
  still loses some, and the gap in which a save went unseen, closed by an earlier fix,
  comes back.
- **D. Stay on 8.2.2.** Nothing is refused. If `notify`'s claim about FSEvents is true the
  shipped app stays exposed to it, and Dependabot keeps offering 9.

Ruled A: raise the limit at start. The rest of this plan is written for it.

### 3. A permanent test for the path. Ruled A (2026-11-30)

`watch_files` depends on the watcher spelling a saved file exactly as `canonicalize` does.
Nothing tests that today; this bump was checked by a throwaway test.

- **A. Add the test** of Task 1, step 7: a real folder, a real watcher, a save by rename,
  and the event's path compared. It runs on all three CI legs from then on, and retries the
  save up to ten times so that a slow machine does not fail it.
- **B. No test.** The walks cover this bump; the next one is checked by hand again.

A real file watcher in a test can fail on a loaded CI machine. Six runs passed here; macOS
and Linux are unknown until CI runs it.

Ruled A: the test is added.

### 4. What the release page says (asked after Task 3)

- **A. Nothing.** One `chore:` commit holds the bump and the raise.
- **B. One line.** The raise is its own commit, first, with a summary a user can read, such
  as "On macOS, the sidebar keeps refreshing with many folders open"; the bump follows as
  `chore:`.

In B the raise stands by itself on 8.2.2, so its line is only true if today's app is seen to
misbehave: that is what M0 looks for.

Recommended: B if M0 shows today's app misbehaving, A if it does not.

## Task 1: the change

Starts only on the owner's go. In the main checkout, on `main`. This plan is committed first,
locally: `docs: plan the notify 9 bump`. Then `git fetch`: `origin/main` is still `0a5fa83`,
local `main` is that plus the plan's commit, and the tree is clean. Otherwise stop and ask.

**The bump**

1. `src-tauri/Cargo.toml`: `notify = "8"` becomes `notify = "9"`.
2. Wait until no `cargo.exe` is running, then
   `cargo update --manifest-path src-tauri/Cargo.toml -p notify --precise 9.0.0` (online; see
   *The bump, rehearsed*). It names three packages: `notify`, `notify-types`, `xxhash-rust`.
   Check: `git diff --numstat -- src-tauri/Cargo.lock` prints `18 11` and
   `git hash-object src-tauri/Cargo.lock` prints `2af57dc8d9fb770a3662fab29c75b7845dca28e0`.
3. `src-tauri/THIRD-PARTY-LICENSES.md`, "Rust dependencies": the `MIT OR Apache-2.0` row 195
   becomes 194, and this row is added after the `Zlib` row (the table has no order to keep):

   ```
   | `BSL-1.0` | 1 — `xxhash-rust` | none for a binary (its notice goes with copies of the source) |
   ```

   The total stays 312. Check by the count of "Regenerating", run with `--locked` by a
   throwaway script: 312, the rows as the file has them, and the rows add up.
4. Gates, each with `--manifest-path src-tauri/Cargo.toml`: `cargo fmt --check`;
   `cargo clippy --workspace --all-targets --locked -- -D warnings`;
   `cargo test --workspace --locked`, whose summary says 218 passed.
5. Commit: `chore: bump notify to 9.0, from Dependabot's #29`. Body:
   "The licence list gains a row for xxhash-rust, which notify now needs."

**The raise, and the test**

6. `src-tauri/Cargo.toml`, above the comment that starts "Tab drags need":

   ```toml
   # An app started from Finder may open too few files for the folder watcher: see
   # `raise_file_limit`. Already in the tree through tauri; this only makes it
   # direct.
   [target.'cfg(target_os = "macos")'.dependencies]
   libc = "0.2"
   ```

   `src-tauri/src/main.rs`, above `fn main()`:

   ```rust
   /// Lift this process's limit on open files to `OPEN_MAX`, or to the hard limit
   /// if that is lower.
   ///
   /// The default for an app is low (`launchctl limit maxfiles`: 256), and the
   /// folder watcher's budget hangs on it: `notify` says FSEvents misbehaves once
   /// a process watches more folders than about a tenth of the limit, and refuses
   /// a folder past a twelfth. At 256 that is 21 folders for the whole app, and a
   /// sidebar with a few folders open reaches it.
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
   ```

   and as the first lines of `main()`, above the comment "Before anything starts a thread":

   ```rust
       #[cfg(target_os = "macos")]
       raise_file_limit();

   ```

   and at the end of `main.rs`'s `tests` module, after a blank line:

   ```rust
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
   ```

   Then `cargo metadata --offline --format-version 1 --manifest-path src-tauri/Cargo.toml`,
   output thrown away. Check: against the commit of step 5 the lockfile's `numstat` is `1 0`
   (the line `"libc",`), and its blob id is the one in *The limit raise, rehearsed*.
7. `src-tauri/src/watch.rs` (ruling 3), at the end of the `tests` module, after a blank line:

   ```rust
       /// The app tells its own files from the rest by comparing an event's path
       /// with the canonical path of each (`watch_files`), so the watcher has to
       /// spell a saved file exactly as `canonicalize` does. Saved the way editors
       /// do it, by a rename over the target, and tried again a few times: an
       /// event from before the watch took hold is allowed to go missing.
       #[test]
       fn a_save_is_reported_under_the_canonical_path() {
           let dir = std::env::temp_dir().join(format!("t4-watch-{}", std::process::id()));
           std::fs::create_dir_all(&dir).unwrap();
           let dir = std::fs::canonicalize(&dir).unwrap();
           let file = dir.join("a.md");
           std::fs::write(&file, "0").unwrap();
           let file = std::fs::canonicalize(&file).unwrap();

           let (tx, rx) = channel::<notify::Result<notify::Event>>();
           let mut watcher = notify::recommended_watcher(move |res| {
               let _ = tx.send(res);
           })
           .unwrap();
           watcher.watch(&dir, RecursiveMode::NonRecursive).unwrap();

           let seen = (1..=10).any(|i| {
               let tmp = dir.join("a.md.tmp");
               std::fs::write(&tmp, i.to_string()).unwrap();
               std::fs::rename(&tmp, &file).unwrap();
               drain(&rx, Duration::from_millis(500), Duration::from_secs(1))
                   .iter()
                   .flatten()
                   .any(|ev| is_content_change(&ev.kind) && ev.paths.contains(&file))
           });
           drop(watcher);
           let _ = std::fs::remove_dir_all(&dir);
           assert!(seen, "no event named {file:?}");
       }
   ```
8. The gates of step 4 again. The summary says 219 passed: the 218 and the test of step 7.
   The macOS test of step 6 does not run on Windows.
9. Commit: `chore: raise the open-file limit on macOS for the folder watcher`. Body, one
   line for each topic with a blank line between:
   "notify 9 refuses a folder past a twelfth of that limit, 256 by default." and
   "A test holds the watcher to the canonical path of a saved file."
   Ruling 4 may reword or squash this commit in Task 5.

## Task 2: change review

The main session reviews the two commits against this plan, fixes what it finds (each fix its
own local commit) and reviews again, until a pass finds nothing. A finding that needs a
decision goes to the owner at once. Findings that are skipped, and limits, go on the list for
Task 4.

## Task 3: the three platforms

Each step on the owner's go.

1. `git push origin main:walk/notify-9`.
2. `gh workflow run ci.yml --ref walk/notify-9`. Pass: `check / windows-latest`,
   `check / macos-latest` and `check / ubuntu-22.04` succeed. This is the first compile of
   `raise_file_limit` and its test, and the first run of the path test on macOS and Linux.
   A failure of the path test goes to the owner as a finding, with the run's output.
3. The walks. On each peer a debug build of the branch's tip, in a worktree, driven as the drive-app
   skill says. **On the Mac every launch is the skill's launch command with `ulimit -S -n 256;` in
   front of it, in the same shell call.** `-S` lowers the soft limit only: without it the hard limit
   drops to 256 as well, and the raise has nothing to raise to. The brief asks for `ulimit -S -n`
   and `ulimit -H -n` from that same call in the report. Without this the peer's own limit is so
   high that the budget is never reached.

   Scratch, outside the repo: a folder `w` with `doc.md` (a copy of
   `examples/kitchen-sink.md`) and forty folders `d01` to `d40`, each holding one `x.md`.
   The app is launched with `w/doc.md` as its document, not with the skill's
   `examples/kitchen-sink.md`: that one sits beside an `img` folder its pictures come from,
   which the app would watch as well, and the sums in *Findings* count one folder for the
   open document. `w` has no `img` folder, and a folder that is not there is not counted
   (*read*, `fsevent.rs`).

   Before S1, in the page: an `eval` that collects errors into `window.__errs` (wrapping
   `console.error`, and listening for `error` and `unhandledrejection` on `window`). The
   skill's tools have no console verb, so this list, and the terminal output of the launch,
   are what "no error" means below. The sidebar's folder is opened with the page's own
   `openFolder(path)`.

   - **S1, a write:** `w/doc.md` open. Append a line on disk. Pass: the page shows it within
     3 s.
   - **S2, a save by rename:** write `w/doc.md.tmp` with one more line and rename it over
     `w/doc.md`. Pass: the page shows it within 3 s.
   - **S3, the sidebar:** `w` open in the sidebar. Create `w/new.md`. Pass: its row appears
     within 3 s. Delete it. Pass: the row goes within 3 s.
   - **S4, many folders:** folders are expanded one after another, each by a click on its row (a
     real one, or a scripted `click()` on its `.tree-row`): the click is what points the watcher at
     the folder (`onTreeClick` calls `syncFolderWatch`), and calling `expandRow` by itself does not.
     After each click, wait until the page's `watchingFolders` names the folder (it is the watched
     folders joined by `"\0"`), then `await folderWatchCall`, which ends when the new watcher is in
     place; so each expansion rebuilds the watcher by itself. Report the longest such wait, and how
     many folders `watchingFolders` names after the ninth click and after the fortieth (10 and 41).
     First `d01` to `d09`; create `w/d09/nine.md`. Pass: its row appears within 3 s. Then `d10` to
     `d40`. Create `w/d40/late.md`. Pass: its row appears within 3 s. Append a line to `w/doc.md`.
     Pass: the page shows it within 3 s. Collapse `d01` and expand it again, then create
     `w/d39/late2.md`. Pass: its row appears within 3 s.
   - **S5, a watched folder goes:** delete `w/d05` on disk while it is expanded. Pass: its
     row goes within 3 s, `window.__errs` is empty, and S1 passes again.
   - **S6, two windows:** `invoke("open_window", { path })` with `w/d01/x.md`; `w/doc.md`
     stays open in the first. Switch to the second window as the skill's note on several
     windows says (`appWindow.label` tells which one a call is in) and close it the way
     that note gives, from a timer, so that the call can still answer. Pass: S1 passes
     again in the first.
   - **S7, themes:** in the page, `listen("themes-changed", …)` counting calls; then write
     `walk.css` into the user themes folder. Under the skill's scratch settings that is
     `$S/home/Library/Application Support/t4-markdown-viewer/themes/` on macOS and
     `$S/config/t4-markdown-viewer/themes/` on Linux. The Windows VM has no scratch
     settings, so there it is `%APPDATA%\t4-markdown-viewer\themes\`, and the file is
     deleted again after the step.
     Pass: the count is above 0 within 3 s.

   On the Mac before those (ruling 1), each launched the same way:

   - **M0, today's app:** a debug build of `origin/main`. Run S4. No pass rule: report what
     each of its four checks did, and anything in `window.__errs` or the terminal (a "Bad
     file descriptor", a file that will not open).
   - **M1, the bump without the raise:** a debug build of the branch's first commit after the
     plan's (the bump). Run S4. Expected: `nine.md`, `late.md` and `late2.md` are not seen
     (the ninth folder is where the sum passes 21, and the sidebar's watcher stays short
     from there), while the line appended to `w/doc.md` is: another watcher reports that
     one, and it is not rebuilt. If `nine.md` is seen and a later one is not, the count is
     lower than reckoned: report it and go on. If all are seen, stop and report: the raise
     is then not shown to be needed, and the owner decides.

   Not walked on any platform: a buffer overflow on Windows, an unmount on Linux, macOS 13.

## Task 4: triage

With the owner, one item at a time, before anything reaches `main` on origin:

1. The "rescan" signal after a lost burst is still not acted on (all three platforms, as
   before). Proposed: defer.
2. Past 853 folders on macOS a folder is still refused without a word, and `watch.rs` still
   skips a refused folder silently on every platform.
3. Programs the app starts on macOS (a link's `open`, the restart after an update) inherit
   the raised limit.
4. Whether FSEvents misbehaves past a tenth of the limit was not verified, beyond what M0
   shows.
5. That an app started from Finder gets 256 rests on `launchctl`'s figure. The walk imitates
   it from a shell; no limit was read from an app Finder started. If Finder gives more, the
   raise is a margin and not a need.
6. What was read and not run: the Windows overflow path, the Linux unmount event, the
   event-id filter on macOS, and the 0.5 s a watcher's stop can take there, which falls on
   the event loop when a window closes. The upgrade guide was not read. And a panic in the
   watcher's thread would end the release app (`panic = "abort"`); none is known to be
   reachable.
7. The updater's `tempfile` is built against `getrandom` 0.4.3 where it was 0.3.4. No walk
   reaches the updater: it needs a published update.
8. macOS 13, the oldest the app supports, was not walked.
9. Any finding from Task 2 or Task 3.

## Task 5: package and land

Each step on the owner's go.

1. `git fetch`. `origin/main` is still `0a5fa83`, and `gh pr view 29 --json state` says
   `OPEN`. Otherwise stop and ask.
2. Ruling 4, put to the owner with M0's result. Then, rehearsed in a throwaway
worktree with
   the trees compared and a backup branch kept:
   - **A:** the raise's commit and any fix commits are squashed into the bump's. One commit:
     `chore: bump notify to 9.0 and raise the macOS file limit, from #29`, with one body line
     for each topic.
   - **B:** the two commits change places, so that the raise comes first and each commit
     builds and passes by itself; the raise's summary becomes the release-note line the
     owner settles, and its body is reworded to be true of 8.2.2 (it must not say what
     `notify` 9 does). The comments in `main.rs` and `Cargo.toml` stay as they are: they
     speak of what `notify` refuses, which is true one commit later, and that is accepted
     for the one commit between. Fix commits are squashed into the commit whose files they
     touch. The
     lockfile of the raise's commit is then `main`'s with the `"libc",` line, written by
     `cargo metadata --offline`, and the gates run on that commit too.
3. `git diff origin/walk/notify-9 main -- src-tauri src` prints nothing. Otherwise stop and
   ask: CI and the walks then run again from a fresh branch name.
4. `git push origin main`. The pull-request notice is expected. CI on `main` passes.
5. Delete `walk/notify-9` on origin, and any second branch step 3 made; each its own ask.
6. Report what Dependabot does with #29 (expected: it closes it by itself).

## Task 6: close out

- `docs/open-items.md`: the entry "`notify` 9 is held back" is ticked and moved, with a
  closing line, to `docs/closed-items.md` under *Deferred*. Each item of Task 4 goes where the
  owner's ruling puts it.
- Archive this plan to `docs/archive/plans/` with a status block: the commits, the CI runs,
  the walk results on each machine, and what was ruled.
- Each peer removes its worktree once the walk branch is deleted, on the owner's go there.
- One `docs:` commit, local; pushed on the owner's go.

## Execution

Serial. Task 1 by a `coder` sub-agent with this plan, the main session reviewing its diff
and gate output. Stop and ask on:

- `origin/main` having moved, or pull request #29 no longer open.
- `cargo update` naming any package but the three, or a `numstat` or blob id that differs.
- Any gate failing, or a test line that says neither 218 passed (step 4) nor 219 passed
  (step 8).
- The recount not giving 312 with the rows of Task 1, step 3.
- A CI leg failing or not starting.
- Any of S1 to S7 failing on the branch's tip, on any machine.
- M1 showing `nine.md`, `late.md` and `late2.md` all seen. M0 and M1 are observations: what
  they are expected to show is not a failed step.

## Risks

- **The raise has never been compiled.** It is macOS-only code written on Windows. CI's macOS
  leg is its first compiler; a mistake there costs a fix commit before any walk starts. The
  function ignores what `setrlimit` returns, so its test failing on CI is the one sign that
  a raise was refused there, and worth reading before it is called a flake.
- **The budget is 9.0.0's own guess.** If FSEvents needs less than a twelfth, 853 folders is
  generous; if the claim about a tenth is wrong, the raise was not needed for safety, only
  to get past the refusal.
- **Three backends were read, one was run.** Windows is measured by a test; Linux and macOS
  rest on reading until Task 3.
- **The path test may flake** on a loaded CI machine. It retries ten times; if it still fails
  now and then, the choice is to loosen it or drop it, and that goes to the owner.
- **Dependabot may move #29** before this lands. The checks of Task 5 catch it.

## Choices made in this plan

Each was clearly the better option to the main session.

- **The new watcher is still built before the old one is dropped.**
  Dropping first would halve the count during a rebuild, and bring back the gap in which a
  save went unseen, which an earlier fix closed. With 853 to spend the doubling does not
  matter.
- **The number 10,240 is written into the function.** `libc` does not give `OPEN_MAX` for macOS. The
  Mac's `setrlimit` man page says "Use rlim_cur = min(OPEN_MAX, rlim_max)", and its SDK's
  `sys/syslimits.h` has `OPEN_MAX` as 10240 (*read on the Mac*, macOS 26.7.1). The Mac's own shell
  has a soft limit far above that, so the system takes more today (*not tested*); 10,240 gives a
  budget of 853, which is enough.
- **The lockfile is cargo's, by the command Dependabot's own result matches**, not copied
  from its branch: the branch can be rewritten at any time.
- **macOS only.** On Linux a watched folder costs no open file, and Windows has no such limit.
