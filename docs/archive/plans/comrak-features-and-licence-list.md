# comrak Without Its Default Features, and the Licence List Plan

> **Status (2026-11-30): done.** Planned and reviewed (four passes, the last with no findings);
> three rulings, all A. Built on the owner's go as `1d4d28d`, with the skill line as `e8cd956`,
> and reviewed (one pass, no findings). The lockfile came out as rehearsed (`0 280`, the same
> blob id) and the recount gave 312. CI passed on all three legs on the temporary branch (run
> 46306644977) and on `main` after the push (run 46345046884), both at `e8cd956`. No walk
> (ruling 1). Triaged on 2026-11-30: nothing to fix; three limits accepted with no trigger
> (`closed-items.md`) and one with a trigger (`open-items.md`). The two deferred entries of the
> *Spec* are closed. Dependabot rebased pull request #29 onto the new `main` by itself.

**Goal:** stop building the parts of `comrak` the app never calls, and make
`src-tauri/THIRD-PARTY-LICENSES.md` count the crates that are really in the build.

- `src-tauri/Cargo.toml` takes `comrak` with `default-features = false`. No version changes.
- `src-tauri/Cargo.lock` loses the packages only those features brought in.
- The Rust table in `THIRD-PARTY-LICENSES.md` is recounted after that.

**Spec:** two entries in `docs/open-items.md` under *Deferred*, both from the triage of
`archive/plans/comrak-1.2-and-tauri-patches.md` and taken up together on the owner's word of
2026-11-30: "`comrak` comes with features the app does not use" and "The licence list's counts
are off". The second names the first as its trigger, so that the list is recounted once.

## Findings (2026-11-30)

Measured on the owner's PC (Windows 11, rustc 1.99.0) in a throwaway worktree of `main` at
`e33a8b8`, outside the repo folder, with its own target folder. What is read or reasoned says so.

### What the default features are, and what the app uses

`comrak` 1.2.0's defaults are `cli`, `syntect-onig` and `bon` (*read*,
`comrak-1.2.0/Cargo.toml`):

- `cli` is its command line tool. It brings `clap`, `shell-words`, `xdg` and `fmt2io`, and
  turns on `shortcodes` (`emojis`), `phoenix_heex`, `attributes` and `grid_table`
  (`unicode-width`).
- `syntect-onig` is a syntax highlighter with the Oniguruma regex library, which is C code its build
  script compiles with `cc` unless a system copy is asked for (*read*, `onig_sys-69.9.3/build.rs`).
- `bon` generates builders for the option structs.

The app uses none of them:

- `render.rs` builds its options with `Options::default()` and `Plugins::default()` and sets
  fields; it calls no builder, so `bon` is not needed.
- It registers one plugin, the heading adapter. Highlighting runs in the page with highlight.js;
  the README says why `syntect` is not used (`README.md`, "Highlighting runs in the webview").
- `shortcodes`, `phoenix_heex`, `attributes` and `grid_table` are extensions that are off
  unless an option turns them on, and `options()` turns on none of them (*read*: each gate on
  one of these features in `comrak-1.2.0/src` tests its option first, or only adds a field, a
  node kind or a helper; the two review passes of this plan read them independently).

### The change, rehearsed

With `comrak = { version = "1.2", default-features = false }`:

| Check | Result |
| --- | --- |
| `cargo metadata --offline`, which rewrites the lockfile | `git diff --numstat` on `Cargo.lock`: `0 280`. 29 packages leave, none is added, none changes version. The one package that stays and changes is `comrak`, which loses its eight lines naming them |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0, "No issues found" |
| `cargo test --workspace --locked` | exit 0, "219 passed": the 218 tests `main` has, and the throwaway test of the row below |
| `cargo fmt --check` | not affected: no Rust file changes |
| The 88 tracked Markdown files through `render()`, before and after | all 88 byte for byte the same (a throwaway test wrote each render to a file; `diff -rq` on the two folders) |
| Release exe, `cargo build --release --locked --features tauri/custom-protocol` | 7,883,264 bytes before, 7,272,960 after: 610,304 bytes (7.7%) smaller. Unsigned, and not built by `cargo tauri build` as the release is |

The lockfile that comes out has the git blob id `33b615cc308263f766c79f534156b29b40244229`
(`git hash-object`); `main`'s is `50cdfef7a95c2c6a0253d12f832b7a57b10207e4`.

The packages that leave the lockfile: `anstream 1.0.0`, `anstyle 1.0.14`, `anstyle-parse 1.0.0`,
`anstyle-query 1.1.5`, `anstyle-wincon 3.0.11`, `bincode 1.3.3`, `bon 3.9.3`, `bon-macros 3.9.3`,
`clap 4.6.6`, `clap_builder 4.6.6`, `clap_derive 4.6.4`, `clap_lex 1.1.0`, `colorchoice 1.0.5`,
`emojis 0.9.0`, `fancy-regex 0.16.2`, `fmt2io 1.0.0`, `is_terminal_polyfill 1.70.2`,
`linked-hash-map 0.5.6`, `once_cell_polyfill 1.70.2`, `onig 6.5.3`, `onig_sys 69.9.3`, `prettyplease
0.2.37`, `shell-words 1.1.1`, `syntect 5.3.0`, `terminal_size 0.4.4`, `unicode-width 0.2.3`,
`utf8parse 0.2.2`, `xdg 3.0.0`, `yaml-rust 0.4.5`.

Crates that reach the build, counted the way the licence list's "Regenerating" section says
(normal and build dependencies from the root, dev dependencies left out):

| Target | Before | After |
| --- | --- | --- |
| `x86_64-pc-windows-msvc` | 342 | 312 |
| `x86_64-unknown-linux-gnu` | 412 | 384 |
| `aarch64-apple-darwin` and `x86_64-apple-darwin` | 346 | 317 |

On Windows 30 leave: 28 of the lockfile's 29 (`xdg` is not a Windows crate), and
`pkg-config` and `rustversion`, which stay in the lockfile for other targets.

Not measured: the time of a clean build before and after (after, the release build compiled
295 crates in 1 min 42 s; the build before it was not a clean one), and render times.

### What else changes in the build

A crate that stays can still be built differently, if a crate that leaves had turned on one of
its features. Compared `cargo metadata`'s resolved features for every crate, before and
after, on the four targets above. Three crates differ, and no other:

| Crate | What it loses | Who still uses it |
| --- | --- | --- |
| `comrak` 1.2.0 | all nine features | the app |
| `regex-automata` 0.4.18, every target | `dfa`, `dfa-build`, `dfa-search`, `nfa`, `perf` (the full DFA engine, which `fancy-regex` had turned on) | `regex`, for `tauri-utils` and `urlpattern` |
| `rustix` 1.1.4, Linux and macOS | `termios` (which `terminal_size` had turned on) | `tempfile` and `xattr` for the updater; on Linux also `async-io`, `polling`, `zbus` and their kin |

- `regex-automata`: `regex`'s own features do not change. Its matcher picks among the
  engines that are built in, and a full DFA was one of them (`meta/wrappers.rs` is gated on
  `dfa-build`; *read*). Every engine gives the same matches (*from knowledge of the crate's
  contract, not tested here*), so only speed could differ, on patterns small enough for a full
  DFA. The app's capabilities name no remote URL patterns.
- `rustix`: a feature only adds a module. No crate that stays asks for `termios`, or the
  resolved features would still show it (*reasoned*).
- `cargo metadata` gives one feature set per crate and does not split build scripts from the
  app, so this comparison errs towards showing more changes, not fewer (*reasoned*).

Everything else in the build has the same version and the same features as now, so its
compiled code is the same (*reasoned from the two facts, not compared as binaries*).

### The licence list

`src-tauri/THIRD-PARTY-LICENSES.md`, "Rust dependencies". Its rows, against `main` now and
against the rehearsed lockfile, grouped as the rows' own labels say:

| Row | The file says | `main` now | After |
| --- | --- | --- | --- |
| Total | 349 | 342 | 312 |
| `MIT OR Apache-2.0` and its spellings | 227 | 218 | 195 |
| `MIT` | 70 | 72 | 67 |
| `Unicode-3.0` and its combinations | 21 | 21 | 20 |
| `MITNFA` (`fmt2io`) | 1 | 1 | 0: the row goes |
| The ten other rows | 30 | 30 | 30, each as the file has it |

- So two rows and the total are wrong today, and the other twelve are right.
- How a crate's `license` string is put in a row, so that the count can be made again. In
  order: a string naming `Unicode-3.0` or `Unicode-DFS-2016` goes to the `Unicode-3.0` row;
  one starting with `CC0-1.0` to `CC0-1.0`; one naming `BSD-3-Clause` to `BSD-3-Clause`; any
  other string with `AND` is its own row; one offering `Unlicense` goes to `Unlicense OR MIT`;
  one offering both `MIT` and `Apache-2.0`, whatever the spelling and whatever third choice it
  adds, to `MIT OR Apache-2.0`; the rest are their own rows. `/` is read as `OR`. The strings
  seen after the change, with their counts:

| Row | Crates | The strings in it |
| --- | --- | --- |
| `MIT OR Apache-2.0` | 195 | `MIT OR Apache-2.0` 145, `Apache-2.0 OR MIT` 35, `MIT/Apache-2.0` 6, `Zlib OR Apache-2.0 OR MIT` 1, `MIT OR Apache-2.0 OR Zlib` 3, `Apache-2.0 / MIT` 1, `MIT OR Zlib OR Apache-2.0` 1, `0BSD OR MIT OR Apache-2.0` 1, `Apache-2.0 OR ISC OR MIT` 2 |
| `MIT` | 67 | `MIT` 67 |
| `Unicode-3.0` | 20 | `(MIT OR Apache-2.0) AND Unicode-3.0` 1, `Unicode-3.0` 18, `(MIT OR Apache-2.0) AND Unicode-DFS-2016` 1 |
| `Unlicense OR MIT` | 10 | `Unlicense OR MIT` 8, `Unlicense/MIT` 2 |
| `MPL-2.0` | 5 | `MPL-2.0` 5 |
| `BSD-3-Clause` | 5 | `BSD-3-Clause AND MIT` 1, `BSD-3-Clause/MIT` 1, `BSD-3-Clause` 3 |
| `CC0-1.0` | 2 | `CC0-1.0 OR MIT-0 OR Apache-2.0` 1, `CC0-1.0` 1 |
| `Apache-2.0 only` | 2 | `Apache-2.0` 2 |
| `ISC` | 2 | `ISC` 2 |
| `Zlib` | 1 | `Zlib` 1 |
| `Apache-2.0 AND MIT` | 1 | `Apache-2.0 AND MIT` 1 |
| `Apache-2.0 AND ISC` | 1 | `Apache-2.0 AND ISC` 1 |
| `BSD-2-Clause` | 1 | `BSD-2-Clause` 1 |
- The 30 that leave on Windows: 23 under `MIT OR Apache-2.0` in one spelling or another, 5
  under `MIT` (`syntect`, `onig`, `onig_sys`, `bincode`, `fancy-regex`), `emojis` under
  `(MIT OR Apache-2.0) AND Unicode-3.0`, and `fmt2io` under `MITNFA`.
- No licence comes in. One goes: `MITNFA`.
- Every crate still declares a licence, and the crates the rows name (`comrak`,
  `rustls-webpki`, `untrusted`, `notify`, `dunce`, `foldhash`, `tao`, `sync_wrapper`,
  `ring`, `dpi`, and the five under `MPL-2.0`) are all still there.
- The list of direct dependencies below the table is right as it is.

Why the list went stale is not known. Nothing in the release skill's checks for a dependency
bump asks for a recount (*read*, `.claude/skills/release/SKILL.md`), so it will drift again
with the next bump that adds or drops a crate (ruling 3).

## Global constraints

- No version of any crate changes. `notify` and pull request #29 are not touched.
- No Rust source changes. If the build needs one, stop and ask.
- No push, workflow run, pull request action or branch delete without the owner's go at that
  moment. No AI attribution.
- The lockfile is written by cargo, never by hand, and only with `--offline`, so nothing new
  can be fetched into it.

## Rulings

Each was put to the owner, one at a time, and is ruled below. The options not taken stay as
the record of what was offered.

### 1. A walk on the three machines before it ships? Ruled A (2026-11-30)

The release skill asks for this ruling for a Dependabot pull request that changes a Cargo crate.
This change is of the same kind, made by hand, so the same question is put.

- **A. No walk.** CI on the three platforms is the check. The renders of 88 files are the same
  byte for byte, the tests pass, no version changes, and only `comrak`, `regex-automata` and
  `rustix` are built differently (*What else changes in the build*).
- **B. A short walk**, as for the bump before it: a debug build on each machine, a document
  rendered, a link followed. It costs a pushed branch, three briefs and their relays, for a
  change that takes code out and puts none in.

Ruled A: no walk.

### 2. CI on macOS and Linux before `main`, or on `main`? Ruled A (2026-11-30)

Nothing here was built on macOS or Linux; CI is what shows it compiles there.

- **A. A temporary branch first.** Push `main` to `walk/comrak-features`, start CI on it by
  hand (`gh workflow run ci.yml --ref`, as done for the bump before it), push `main` when it is
  green, delete the branch. Three asks more; `main` never goes red.
- **B. Push `main` and watch its CI.** If a leg fails, the fix is a second commit on a pushed
  `main`, which cannot be squashed into the first.

Ruled A: the temporary branch first.

### 3. Keeping the list right from now on. Ruled A (2026-11-30)

- **A. One line in the release skill:** any change that adds or drops a crate, whether
  Dependabot's pull request is merged or the bump is redone locally, recounts the Rust table as
  its "Regenerating" section says. No script is added to the repo.
- **B. The same, with a checked-in script** that prints the table's counts.
- **C. Nothing.** The list drifts again and is caught the next time someone counts.

Ruled A: the line in the release skill, and no script in the repo.

## Task 1: the change

Starts only on the owner's go; settled rulings are not one. In the main checkout, on `main`.
This plan is committed first, locally, once its review loop is
done: `docs: plan comrak without its default features and the licence recount`. Then
`git fetch`: `origin/main` is still `e33a8b8`, local `main` is that plus the plan's commit, and
the tree is clean. Otherwise stop and ask.

1. `src-tauri/Cargo.toml`: `comrak = "1.2"` becomes
   `comrak = { version = "1.2", default-features = false }`, under a comment in the file's own
   style: `# The parser only. comrak's defaults add its command line tool and a syntax` /
   `# highlighter, and the app calls neither.`
2. Wait until no `cargo.exe` is running (the editor's rust-analyzer starts its own when
   `Cargo.toml` changes), then
   `cargo metadata --offline --format-version 1 --manifest-path src-tauri/Cargo.toml`, output
   thrown away. Check: `git diff --numstat -- src-tauri/Cargo.lock` prints `0 280`, and
   `git hash-object src-tauri/Cargo.lock` prints `33b615cc308263f766c79f534156b29b40244229`.
3. Gates, each from the repo root with `--manifest-path src-tauri/Cargo.toml`:
   `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`;
   `cargo test --workspace --locked`, whose summary says 218 passed.
4. `src-tauri/THIRD-PARTY-LICENSES.md`, "Rust dependencies": the total 349 becomes 312; the
   `MIT OR Apache-2.0` row 227 becomes 195; the `MIT` row 70 becomes 67; the `Unicode-3.0` row
   21 becomes 20; the `MITNFA` row is removed. Under "Regenerating", after its last paragraph,
   this paragraph is added, so the file says by itself how its table is counted:

   ```
   A `license` string goes to the first row it fits, in this order: one naming
   `Unicode-3.0` or `Unicode-DFS-2016`; one starting with `CC0-1.0`; one naming
   `BSD-3-Clause`; any other string with `AND`, which is its own row; one
   offering `Unlicense`; one offering both `MIT` and `Apache-2.0`, whatever the
   spelling or third choice. Any other string is its own row. `/` reads as `OR`.
   ```

   Nothing else in the file changes.
5. Check the table against the tree: run the count again on the main checkout with `--locked`,
   by a throwaway script in the session's scratch folder that follows "Regenerating" as step 4
   leaves it (no script goes into the repo, ruling 3). It gives 312 and the row
   numbers of step 4, and the rows add up to the total.
6. `.claude/skills/release/SKILL.md` (ruling 3): in the checks for a Dependabot pull request,
   after the sentence that ends "whether it needs a walk before it ships.", this is added,
   wrapped and indented as the lines around it:

   ```
   A change that adds or drops a crate (a `name =` line added to or gone from
   `Cargo.lock`), merged or redone locally, recounts the Rust table in
   `src-tauri/THIRD-PARTY-LICENSES.md` as its "Regenerating" section says:
   nothing else compares that table with the lockfile.
   ```
7. Commits, local:
   - `chore: build comrak without its default features and recount licences`,
     holding `Cargo.toml`, `Cargo.lock` and `THIRD-PARTY-LICENSES.md`. Body, one line for each
     topic with a blank line between:
     "30 crates leave the Windows build; a plain release exe loses 0.6 MB." and
     "THIRD-PARTY-LICENSES.md counts the 312 crates that are left."
   - `docs: recount the licence list when a crate comes or goes`, holding the skill line.

## Task 2: change review

The main session reviews the commits against this plan, fixes what it finds (each fix its own
local commit) and reviews again, until a pass finds nothing. A finding that needs a decision
goes to the owner at once. Findings that are skipped, and limits, go on the list for Task 4.

## Task 3: the other platforms

Each step on the owner's go, and as ruling 2 says.

- `git push origin main:walk/comrak-features`, then
  `gh workflow run ci.yml --ref walk/comrak-features`. Pass: `check / windows-latest`,
  `check / macos-latest` and `check / ubuntu-22.04` succeed.
- No walk (ruling 1).

## Task 4: triage

With the owner, one item at a time:

1. The full DFA engine leaves `regex-automata`: same matches, speed not measured.
2. The exe size is from a plain `cargo build`, not the release pipeline; the installers were
   not built.
3. Clean build time and render time were not measured.
4. The skill line of ruling 3 fires on a crate coming or going. It misses a bump that changes
   a crate's `license` string and nothing else, and it fires for a crate that only macOS or
   Linux reaches, which the Windows count does not see.
5. Any finding from Task 2 or Task 3.

## Task 5: package and land

Each step on the owner's go.

1. If Task 2 added fix commits: squash each into the commit whose files it touches (the
   `chore:` commit, or the `docs:` commit for the skill line), rehearsed in a throwaway worktree
   with the trees compared and a backup branch kept.
2. `git diff origin/walk/comrak-features main -- src-tauri src` prints nothing. Otherwise stop
   and ask: CI then runs again on the new tree, from a fresh branch name, before `main` is
   pushed.
3. `git push origin main`. The pull-request notice is expected. A change under `src-tauri`
   starts CI on `main`; it passes.
4. Delete `walk/comrak-features` on origin, and any second branch step 2 made; each is its own
   ask.
5. Report what Dependabot does with pull request #29, whose branch touches the same two files.

## Task 6: close out

- `docs/open-items.md`: the two entries of the *Spec* are ticked and moved, with a closing
  line, to `docs/closed-items.md` under *Deferred*. Each item of Task 4 goes where the owner's
  ruling puts it: deferred, to `open-items.md` under *Deferred* with a reopen trigger; accepted
  with a trigger, to `open-items.md` under *Accepted limits*; accepted with none, to
  `closed-items.md` under *Accepted limits*.
- Archive this plan to `docs/archive/plans/` with a status block: the commit, the CI runs, and
  what was ruled.
- One `docs:` commit, local; pushed on the owner's go.

## Execution

Serial, by the main session: each edit is a few lines in one file. Stop and ask on:

- `origin/main` having moved, local `main` holding anything but the plan's commit on top of it,
  or the tree not being clean.
- The lockfile's `numstat` or blob id differing from the rehearsal.
- Any gate failing, or the test line not saying 218 passed.
- The recount not giving the numbers of Task 1, step 4.
- A CI leg failing or not starting.

## Risks

- **Built on Windows only.** macOS and Linux lose `termios` from `rustix` and the same DFA
  engine; that they still compile is reasoned. CI is what shows it.
- **88 documents are not every document.** The renders match on the repo's Markdown files and
  the tests pass. That the removed extensions cannot change a render while their options are
  off is reasoned from how `comrak` gates them, not proved for every input.
- **The lockfile and Dependabot.** Pull request #29 edits the same files. Dependabot rebases
  its own branch; if it does not, that pull request shows a conflict until it does.

## Choices made in this plan

Each was clearly the better option to the main session.

- **No feature is kept.** The build and the tests pass with none, so there is nothing to keep
  one for.
- **The main session makes the change itself**, where a larger one goes to a sub-agent: one
  line of `Cargo.toml`, a lockfile cargo writes, and five numbers.
- **The file's "Regenerating" section gains the grouping rule.** Without it the table cannot be
  counted again the same way once this plan is archived, and the skill line of ruling 3 points
  at that section.
- **One `chore:` commit for the build change and the recount.** The table is only right for
  the lockfile it was counted from, so the two belong together.
- **The count is taken for the Windows target only**, as the file has always done and says.
