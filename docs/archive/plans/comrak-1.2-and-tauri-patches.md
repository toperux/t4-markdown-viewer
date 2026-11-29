# comrak 1.2 and the tauri patches Plan

> **Status (2026-11-30): done.** Planned and reviewed (eight passes); four rulings, all A. Built on
> the owner's go as `10e64a8` and reviewed (one pass, no findings). CI passed on all three legs on
> the walk branch (run 46245578945) and on `main` after the push (run 46285051786). Walked at
> `10e64a8` on Windows 11 Pro 10.0.26300 (WebView2 158), macOS 26.7.1 (WebKit 21624.5.1.11.3) and
> Ubuntu 26.04.1 (WebKitGTK 2.52.6, under Xvfb): S1 to S6 passed on each, and `upper.SVG` loads at
> 560 px on all three. Two departures from Task 3: there is no link icon on a heading to click (its
> link is empty and unstyled by design), so in S1 a scripted click on the heading's `a.anchor` stood
> in; and "start from zoom 100" was in the brief to the peers, not in S6. Triaged on 2026-11-29 and
> 2026-11-30: nothing to fix; four items deferred and one limit accepted with a trigger
> (`open-items.md`), six limits accepted with none (`closed-items.md`). Dependabot closed pull
> request #28 by itself within three minutes of the push and opened #29 for `notify` alone.

**Goal:** land three of the four bumps in Dependabot's pull request #28 on `main`, with the
changes they need in `render.rs`:

- `comrak` 0.59.0 → 1.2.0, the Markdown parser.
- `tauri` 2.12.5 → 2.12.7 and `tauri-build` 2.7.4 → 2.7.6, with the five `tauri-*` crates
  that follow them.

`notify` stays on 8.2.2. Its 9.0.0 is a rewrite of every backend and gets a plan of its own
(*notify 9, out of scope*).

**Spec:** the owner's rulings of 2026-11-29: split the pull request, `comrak` and `tauri` now
and `notify` later; and the release skill's rule for a Dependabot bump that needs changes of
its own: it is redone locally as a `chore:` commit naming the pull request. No security alert
is attached (`gh api repos/{owner}/{repo}/dependabot/alerts`: 0 open), so nothing forces the
timing.

## Findings (2026-11-29)

Measured by the main session on Windows 11 with `rustc` 1.99.0, in throwaway worktrees, unless
marked *read* or *reasoned*. "Read by a sub-agent" means a reader agent went through the source
diff of the two versions and the main session did not check the claim. Local `main` is
`3e4eff1`, one `docs:` commit ahead of `origin/main` (`5e1c08a`, fetched 2026-11-29).

### Pull request #28 as it stands

- One commit, `542155e`, on `8783915`. Local `main` is eight commits ahead of that, none
  touching `src-tauri` or `src`. It changes `src-tauri/Cargo.toml` (two lines) and `src-tauri/Cargo.lock`.
- Its checks failed on all three platforms with one error:
  ``error[E0050]: method `enter` has 4 parameters but the declaration in trait
  `comrak::adapters::HeadingAdapter::enter` has 3`` (the log points at `render.rs:147`, inside
  the signature that starts at `:146`).
- Its lockfile changes 19 packages. All 577 registry packages name
  `registry+https://github.com/rust-lang/crates.io-index`.

### The bump, redone locally (rehearsed)

- `comrak = "0.59"` becomes `"1.2"` in `Cargo.toml`, then three `cargo update -p <crate>
  --precise <version>` runs (Task 1). `cargo` checks each download against the registry's
  checksum.
- The lockfile then changes 16 packages: exactly pull request #28's 19 less `notify`,
  `notify-types` and `xxhash-rust`. All 576 registry packages name the crates.io index. The 16:
  - changed: `comrak` 0.59.0 → 1.2.0, `tauri` 2.12.5 → 2.12.7, `tauri-build`, `tauri-codegen`
    and `tauri-macros` 2.7.4 → 2.7.6, `tauri-runtime` 2.12.2 → 2.12.4, `tauri-runtime-wry`
    2.12.3 → 2.12.5, `tauri-utils` 2.10.2 → 2.10.4;
  - a second version added beside the one there: `sha2` 0.11.2, `digest` 0.11.3,
    `block-buffer` 0.12.1, `crypto-common` 0.2.2, `cpufeatures` 0.3.1;
  - new: `unicode-width` 0.2.3, `const-oid` 0.10.3, `hybrid-array` 0.4.15.
- `unicode-width` is for `comrak`. The `sha2` 0.11 generation is for `tauri-codegen`, which
  runs when the app is built, not in it; the 0.10 generation stays in the lockfile for `wry`.
- With Task 1's edits to `render.rs`: `cargo fmt --check` exits 0; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` finds no issues; `cargo test --workspace --locked`
  says `218 passed; 0 failed`. Without them, on the compile fix alone: `216 passed; 2 failed`.

### comrak 0.59.0 → 1.2.0

Rows 1 to 6 need an edit (Task 1). Rows 7 to 12 change what a reader sees, or could, and need
none. Each was run under both versions unless marked.

| # | What changed upstream | Consequence here |
| --- | --- | --- |
| 1 | `HeadingAdapter::enter` lost its source-position parameter; `HeadingMeta` gained a `sourcepos` field | The compile error. `HeadingIds::enter` (`render.rs:146`) reads `heading.sourcepos` |
| 2 | A task item that opens with a link reference definition (`- [x]: /u`, then `[ ] a` on the next line) reports its box where the box is (line 2, column 4), not at the definition's label | Ticking that box used to be refused; now it is written to the right byte (`toggle_task` returns 13). The test `toggle_task_refuses_a_reference_label_for_the_box` and a comment in `toggle_task` describe the old report. The byte check stays: it guards the user's file |
| 3 | A padded table cell's position ends one column before it starts (`3:2-3:1`); it used to end where it starts (`3:2-3:2`) | `table_cost_never_undercounts_padding` picked padded cells out by "starts where it ends" and finds none. No effect outside the test |
| 4 | Tables treat only space and tab as spacing; a vertical tab or form feed no longer counts (*read*, `scanners.re`: `table_spacechar = [ \t]`, was `[ \t\v\f]`) | A delimiter row holding one of the two is text, not a table: the sixth sample of the same test. `table_cost` (its `matches!` at `render.rs:90`) and `row_cells` (its `trim_end_matches` at `render.rs:112`) still count the two as spacing, which only overcharges |
| 5 | A fresh `Anchorizer` keeps the empty id for itself, so a heading with nothing to make a slug of gets `-1`, where it got the empty id | Three such headings get `-1`, `-1-1`, `-1-2` from `HeadingIds` and `-1`, `-2`, `-3` from comrak itself: the ids stay unique, but "byte for byte comrak's" no longer holds for them. On 0.59.0 both gave the empty id, `-1`, `-2` |
| 6 | The table cell scanner takes a backslash together with whatever follows it; it used to take the longest run (*read*, `scanners.re`) | A pipe after two backslashes now ends a cell. `row_cells` does not count a pipe that follows a backslash, so it counts fewer cells and charges more padding: the safe direction, and its comment as it stands says why in the old terms (Task 1 rewords it). Measured: over 600,000 generated documents (319,278 tables, 543,520 padded cells in 148,994 documents) `table_cost` was never under comrak's padding, and exact in 69,861 |
| 7 | A line holding only `:` or `~` after a paragraph line opens a description list; it needed a space or tab after it | `T`, then `:` on its own line, renders as a term with empty details, where it was a paragraph. `details()` (`render.rs:120`) does not count such lines, so they pass the `MAX_DETAILS` guard. Measured with description lists forced on, in four spellings (debug build): 20,000 details in one list took 108 to 157 ms and 80,000 took 431 to 633 ms, four times the input for four times the time. So the reparse the guard was made for is gone in 1.2, and the gap costs nothing measured. The guard is left as it is here; whether to keep it is a triage item (Task 4) |
| 8 | A task box needs a space, tab or line end after its `]` | `- [x]**b**`, and a box followed at once by a code span, are list items with the brackets as text, where they were checkboxes |
| 9 | Block content has its line endings normalised | A code block in a CRLF file no longer carries a carriage return in its text (`a\r\nb\r\n` became `a\nb\n`) |
| 10 | A fenced `math` block is only special with an option the app leaves off | Its `<code>` loses `data-math-style="display"`. Nothing in `src/` reads that attribute |
| 11 | A setext heading under a link reference definition starts at its title line, not at the definition | Its `data-sourcepos` starts one line later (`2:1-3:3`, was `1:1-3:3`). Copying the section then starts at the title (*reasoned*: `section` reads the same parse) |
| 12 | Where lists, list items and some inlines end is computed differently | The repo's 87 Markdown files and the two test fixtures render byte for byte the same under both versions once `data-sourcepos` values are taken out. 68 of the 89 differ in those values only (619 attributes: 578 on `<li>`, the rest on `<code>`, `<dt>`, `<ul>`, `<dl>`, `<strong>`, `<em>`), and in those files none differs in a start line (row 11 is the one case found where one does). The page reads the start line to tick a box or copy a section (`app.js:5684`, `app.js:5719`), so those are unaffected. `placeMark` (`app.js:4482`) keeps the whole value: a reading place saved by the old version on a list item may fail to restore once (*reasoned, not measured*) |

Read by a sub-agent, not measured:

- No new option is on by default. The padded-cell cap is now per document, the larger of
  500,000 and the input's size in bytes (`parser/mod.rs:466`); the app's own gate
  (`MAX_TABLE_PADDING`, 500,000 per document) is at or below it.
- The text left for dropped raw HTML is unchanged, as is what counts as a dangerous URL. Lines
  still end on `\n`, `\r\n` or a bare `\r`. `parse_document` cannot be cut short.
- Edge changes in autolinks (hosts ending in `.` or `_`, emails written with escapes), in
  footnotes (a reference is one only if its label is defined; a label defined twice keeps one
  definition), in mismatched `~` runs, in where front matter ends, and one nesting limit of 100
  for every container. One was seen by accident: a fixture repeated three times, so that it
  defines `[^1]` three times, renders its notes differently (0.59.0 opens a footnotes block
  where the second definition sits; 1.2.0 does not). None of the others was run.
- Its release notes list fixes for slow parsing of hostile input (escaped pipes in cells,
  autolink domains, long `>` runs, strikethrough runs). None was timed here.

### tauri 2.12.5 → 2.12.7

Read by a sub-agent from the source diffs of the seven crates. Nothing was run beyond the build
and the tests.

| What changed upstream | Consequence here |
| --- | --- |
| `emit` and `emit_to` release their locks before running script in a webview (a deadlock fix) | Every event the app sends goes this way (`main.rs`, `session.rs`, `update.rs`, `watch.rs`): live reload, folder changes, themes, update progress |
| On macOS `app.restart()` starts the new copy with `open -n -g`; `-g` is new and means "not to the front" | After an update is installed on macOS (`update.rs:203`) the relaunched app may open behind other windows (*reasoned*). Not reachable by a walk: it needs a published update |
| A text file's type comes from its extension, lower-cased, before its content is looked at | An image named `.SVG` is served as `image/svg+xml` (a fix). The app's own files keep their types (*reasoned*) |
| `tauri-codegen` hashes scripts for the content security policy with `sha2` 0.11 | Same algorithm; the hashes were not compared before and after |
| Resize handling for windows without decorations; an empty URL in a new-window request; colour parsing in the config; absolute resource paths on Windows; a WebKit data-store option | Not reached: the app's windows are decorated, it opens no new webview windows, and its config has none of those keys |

`scripts/bundle.global.js` (the page's `__TAURI__` API) changed; its command names are the
same in both versions and the rest of the minified file was not read.

### The AppImage restart arm, read against Tauri 2.12.7

`open-items.md` holds an accepted limit that reopens "at every Tauri bump": inside an AppImage
the app restarts itself after an update with its own copy of what Tauri does (`main.rs:2331`).
Read against 2.12.7: the `RuntimeRunEvent::Exit` arm (`app.rs:1452-1454`) and `restart`
(`process.rs:83-88`) are line for line what they were in 2.12.5, and so is the path the entry
says the arm does not reach, a failed `request_exit` (`app.rs:623-627`). The one change in
`process.rs` is the macOS `-g` above. So the arm still matches, and the entry's version stamp
moves to 2.12.7 at close-out.

### The size limits, re-measured

The app's limits were set on older comrak versions (`MAX_MARKDOWN_BYTES`, `main.rs:55`;
`MAX_TABLE_PADDING` and `MAX_DETAILS`, `render.rs:31-32`). Debug builds of both versions, heap
peak counted by a throwaway allocator in the test, each document rendered once unless said:

| Document | 0.59.0 | 1.2.0 |
| --- | --- | --- |
| 4 MB of `*a* `, the largest emphasis-heavy file the app takes | 6.4, 6.4, 7.1 s; 1,205 MB | 9.2, 9.7, 10.3 s; 1,205 MB |
| A table at the padding limit (1,000 columns, 500 one-cell rows) | 516 ms; 160 MB | 579 ms; 171 MB |
| `[^1]` a million times (4 MB) | 3.9 s; 2,320 MB | 3.9 s; 1,256 MB |
| 5,000 details, the limit | 43 ms; 8 MB | 44 ms; 8 MB |

So memory is the same or lower. The emphasis file is about 45% slower in a debug build, which
is not what ships. Timed again with the test profile optimised as the release is (`opt-level =
"s"`; no link-time optimisation), three renders each, the old version timed before and after
the new one:

| Document | 0.59.0 | 1.2.0 |
| --- | --- | --- |
| 4 MB of `*a* ` | 1.11 to 1.13 s | 1.22 to 1.28 s |
| A table at the padding limit | 154 to 160 ms | 184 to 190 ms |
| `[^1]` a million times | 1.17 to 1.23 s | 0.70 to 0.73 s |
| 4 MB of plain paragraphs | 54 to 58 ms | 57 to 60 ms |
| The example fixture, 200 times over (804 KB) | 30 to 39 ms | 31 to 34 ms |

So of the two worst cases the limits allow, the emphasis file is 8% to 15% slower and the table
15% to 23% slower; the footnote case is about 40% faster, and ordinary text is the same. No
limit needs moving. The comment at `render.rs:28-30` ("About a third of a second each at the
limit") matches neither version here: the table took about a sixth of a second and the details
far less.

### The licence list

`src-tauri/THIRD-PARTY-LICENSES.md` counts the crates that reach the Windows release build, by
licence. Counted the way the file's own "Regenerating" section says (`cargo metadata --locked
--filter-platform x86_64-pc-windows-msvc`, walking the resolved graph from the root, dev
dependencies left out):

- This bump adds four crates under `MIT OR Apache-2.0` (`unicode-width` 0.2.3, `hybrid-array`
  0.4.15, `const-oid` 0.10.3, and `windows-sys` 0.52.0, a second version of a crate the build
  already has at 0.61) and drops one under `MIT` (`generic-array` 0.14.7). 339 crates become
  342. On Windows the `sha2` 0.10 generation gives way to 0.11, like for
  like. No licence the list does not already have comes in.
- The list was already off before this bump: it says 349 crates, and `main` counts 339. A
  re-audit is a triage item.

### notify 9, out of scope

For its own plan. What is known:

- `notify` 9.0.0 on macOS refuses a watch once the process watches more folders than its
  open-file limit divided by twelve, counted across every watcher (*read by the main session*,
  `notify-9.0.0/src/fsevent.rs:981-987`, `:588-603`). `watch.rs:81` ignores the error, so the
  folder would go unwatched without a word.
- Not measured: the limit inside the app on the owner's Mac, and how many folders the app
  watches in ordinary use. That measurement comes first.
- Compiled against `notify` 9.0.0, `watch.rs` builds and lints clean on Windows as it is.

### Found on the way, not from this bump

`src-tauri/Cargo.toml` takes `comrak` with its default features, which include its command
line tool (*read by a sub-agent*, `comrak-1.2.0/Cargo.toml:75-79`). The lockfile carries what
that pulls in, `clap`, `syntect`, `onig`, `shell-words` and `xdg` among it. The app calls none of
it (*reasoned*: `render.rs` uses the parser, the HTML writer and the heading adapter only). In
1.2 that tool also turns on grid tables, which is what brings `unicode-width` in
(`comrak-1.2.0/Cargo.toml:64-80`): so the unused features add a crate in this very bump. To
put to the owner at triage.

## Global constraints

- No dependency change beyond the three bumps. `notify` is not touched.
- Pull request #28 is not touched: no comment, no close, no push to its branch.
- No push, workflow run, pull request action or branch delete without the owner's go at that
  moment. No AI attribution.
- The walks (ruling 1) run on the peers (Windows VM, Linux VM, Mac), never on the
  host PC, from the pushed `walk/comrak-1.2` branch. The main session briefs each peer with a
  self-contained brief and relays what it reports. Each peer works in a worktree under
  `.claude/worktrees/`, builds and drives the debug build as the drive-app skill says, and
  backs up and restores `config.json` and `session.json` as it says.
- Each peer first reads `rustc --version`. `tauri` 2.12.7 asks for 1.90 and `comrak` 1.2.0
  for 1.89 (their `Cargo.toml`). Older than 1.90: the peer stops and asks the owner there
  before updating anything.
- Dependabot's weekly run is next expected about 2026-12-03: its scheduled pull requests of
  the last six weeks (#17, #19, #23, #25, #27, #28) were opened on Thursdays near 18:55 UTC
  (*seen in their timestamps; `dependabot.yml` names no day, so it could come sooner*). It may rewrite #28. The `--precise` versions in Task 1
  keep this change on what was measured, whatever is published by then.

## Rulings

Each was the owner's, and each was ruled A on 2026-11-29. The plan below is written to them.

### 1. A walk before it ships? Ruled A (2026-11-29)

- **What it is.** The release skill leaves it to the owner whether a change to a crate in the
  shipped runtime is walked in the running app before it ships. This change has two such:
  `comrak`, which is the same code on every platform, and `tauri`, which is not.
- **Why now.** Task 3 is written around the answer.
- **What is known.** The test suite passes on Windows (218 of 218) and would run on all three
  platforms in Task 3's CI run. It covers the render and the write-back, not a webview. The
  `tauri` changes were read, not run: the one the app leans on is how events are sent to the
  page, which every live reload and every setting shared between windows uses.
- **A. The short smoke in Task 3 on all three platforms.** Six steps on each peer. Costs a
  debug build and a drive on three machines, and the Mac's window opens on the owner's desktop.
  It is the only run of the `tauri` changes before they ship.
- **B. Windows only.** One machine. `tauri`'s event change is shared code, so one platform
  shows most of it (*reasoned*); macOS and Linux webviews stay unwalked.
- **C. No walk.** CI on three platforms only. Nothing shows the app starting or an event
  arriving with the new `tauri` until someone runs a build.
- **Recommended: A.** Every earlier Cargo bump was walked on all three, and this one moves
  more than they did.
- **Ruled: A**, by the owner on 2026-11-29.

### 2. Headings with nothing to make an id of (row 5). Ruled A (2026-11-29)

- **What it is.** A heading that is empty, or holds only punctuation (`# !`), has no text for
  an id. With comrak 1.2 the app would give three of them the ids `-1`, `-1-1`, `-1-2`;
  comrak itself gives `-1`, `-2`, `-3`. Each heading's own link icon works either way, and no
  two headings share an id either way. What differs: a link written by hand to `#-2` lands
  only with comrak's numbering. Whether GitHub numbers them the same way is not known.
- **Why now.** The bump causes it, and the code says of itself that its ids are comrak's.
- **A. Fix it here.** Five lines in `HeadingIds::enter` and one assertion; rehearsed, and the
  ids then match comrak's for seven such headings in a row.
- **B. Accept it.** Those lines and the assertion come out of Task 1, and it goes to triage as
  a limit. The test's doc comment, walk step S3 and the `42 35` check change with it.
- **Recommended: A.**

### 3. Two dead characters in the table guard (row 4). Ruled A (2026-11-29)

- **What it is.** `table_cost` and `row_cells` treat a vertical tab and a form feed as table
  spacing, because comrak 0.59 did. comrak 1.2 does not.
- **A. Take them out.** Two lines. The guard then counts what comrak counts; the
  600,000-document run was made this way.
- **B. Leave them.** A line holding one of the two is charged as a table row when it is not
  one: the guard can only overcharge. The test's sixth sample changes all the same, since it
  is no longer a table in 1.2, and the `42 35` check changes.
- **Recommended: A.**

### 4. The release page. Ruled A (2026-11-29)

- **What it is.** The release skill makes a redone bump a `chore:` commit, and `chore:`
  commits stay off the release page. So what a reader can see changing stays off it too:
  a box after a link definition can be ticked (row 2), a line holding only `:` makes a
  description list (row 7), `- [x]**b**` stops being a checkbox (row 8), and rows 9 to 11.
- **A. Keep to the rule.** Nothing on the release page.
- **B. A line on the release page.** That needs a second commit without a prefix, and so a
  decision on what it holds.
- **Recommended: A.** Each is an edge of the Markdown syntax, not a feature.

## Task 1: the change

Only on the owner's go. On `main`, in the working tree. The `coder` agent does steps 2 to
5 and reports the gates' output; the main session reads the diff and does steps 1 and 6.

1. `gh pr view 28 --json state,headRefOid` says `OPEN` and a head starting `542155e`;
   otherwise stop and ask. Then commit this plan, local: `docs: plan the comrak 1.2 and tauri
   patch bump`.
2. In `src-tauri/Cargo.toml`, `comrak = "0.59"` becomes `comrak = "1.2"`. Nothing else in
   the file changes.
3. From the repo root, in this order:

   ```
   cargo update --manifest-path src-tauri/Cargo.toml -p comrak --precise 1.2.0
   cargo update --manifest-path src-tauri/Cargo.toml -p tauri --precise 2.12.7
   cargo update --manifest-path src-tauri/Cargo.toml -p tauri-build --precise 2.7.6
   ```

   Check: `git diff --numstat` says `100 29` for `src-tauri/Cargo.lock` and `1 1` for
   `src-tauri/Cargo.toml`, and names no other file; the lockfile's changed packages are the 16
   named in *The bump, redone locally* (`git diff -U0 -- src-tauri/Cargo.lock` shows them); `notify` is still 8.2.2; no `source` line names anything but
   the crates.io index. Otherwise stop.
4. Make the change below to `src-tauri/src/render.rs`, and nothing else. Make it by editing
   the file: the block is for reading, its blank context lines carry no leading space, and
   `git apply` does not take it. Then run `cargo fmt --manifest-path src-tauri/Cargo.toml`.
   Check: `git diff --numstat -- src-tauri/src/render.rs` says `42 35`. Otherwise stop.

```diff
diff --git a/src-tauri/src/render.rs b/src-tauri/src/render.rs
index 05f7034..d5e84fc 100644
--- a/src-tauri/src/render.rs
+++ b/src-tauri/src/render.rs
@@ -1,5 +1,5 @@
 use comrak::adapters::{HeadingAdapter, HeadingMeta};
-use comrak::nodes::{AstNode, NodeValue, Sourcepos};
+use comrak::nodes::{AstNode, NodeValue};
 use comrak::options::Plugins;
 use comrak::{format_html_with_plugins, parse_document, Anchorizer, Arena, Options};
 use std::collections::{HashMap, HashSet};
@@ -87,7 +87,7 @@ fn table_cost(md: &str) -> usize {
         if body.contains('-')
             && body
                 .bytes()
-                .all(|b| matches!(b, b'|' | b'-' | b':' | b' ' | b'\t' | b'\x0b' | b'\x0c'))
+                .all(|b| matches!(b, b'|' | b'-' | b':' | b' ' | b'\t'))
         {
             width = width.max(cells);
         }
@@ -98,8 +98,8 @@ fn table_cost(md: &str) -> usize {
 
 /// The fewest cells a table row makes of `line`: one after each `|` but a
 /// leading one, and one more for anything after the last. Exact for a
-/// delimiter row. comrak's cell scanner takes the longest match, so a `|`
-/// straight after a `\` — `\\|` included — may be part of a cell and is not
+/// delimiter row. comrak's cell scanner takes a `\` together with whatever
+/// follows it, so a `|` straight after a `\` may be part of a cell and is not
 /// counted, which only undercounts cells.
 fn row_cells(line: &str) -> usize {
     let b = line.as_bytes();
@@ -107,11 +107,7 @@ fn row_cells(line: &str) -> usize {
         .filter(|&i| b[i] == b'|' && (i == 0 || b[i - 1] != b'\\'))
         .count();
     let lead = usize::from(line.starts_with('|'));
-    let tail = usize::from(
-        !line
-            .trim_end_matches([' ', '\t', '\x0b', '\x0c'])
-            .ends_with('|'),
-    );
+    let tail = usize::from(!line.trim_end_matches([' ', '\t']).ends_with('|'));
     (pipes + tail).saturating_sub(lead).max(1)
 }
 
@@ -143,15 +139,17 @@ struct Ids {
 }
 
 impl HeadingAdapter for HeadingIds {
-    fn enter(
-        &self,
-        out: &mut dyn fmt::Write,
-        heading: &HeadingMeta,
-        sourcepos: Option<Sourcepos>,
-    ) -> fmt::Result {
+    fn enter(&self, out: &mut dyn fmt::Write, heading: &HeadingMeta) -> fmt::Result {
         let ids = &mut *self.0.lock().unwrap();
-        // A fresh anchorizer has nothing to avoid, so this is the bare slug.
-        let slug = Anchorizer::new().anchorize(&heading.content);
+        // A fresh anchorizer has only the empty id to avoid, which comrak keeps
+        // for itself, so this is the bare slug unless there is nothing to make
+        // one of. That comes back as `-1` and then `-2`, where a heading that reads
+        // `-1` comes back as `-1` and then `-1-1`.
+        let mut fresh = Anchorizer::new();
+        let mut slug = fresh.anchorize(&heading.content);
+        if slug == "-1" && fresh.anchorize(&heading.content) == "-2" {
+            slug.clear();
+        }
         let mut n = ids.next.get(&slug).copied().unwrap_or(0);
         let id = loop {
             let id = if n == 0 {
@@ -159,7 +157,7 @@ impl HeadingAdapter for HeadingIds {
             } else {
                 format!("{slug}-{n}")
             };
-            if !ids.taken.contains(&id) {
+            if !id.is_empty() && !ids.taken.contains(&id) {
                 break id;
             }
             n += 1;
@@ -167,7 +165,7 @@ impl HeadingAdapter for HeadingIds {
         ids.next.insert(slug, n);
         ids.taken.insert(id.clone());
         write!(out, "<h{} id=\"{DOC_ID_PREFIX}{id}\"", heading.level)?;
-        if let Some(sp) = sourcepos.filter(|sp| sp.start.line > 0) {
+        if let Some(sp) = heading.sourcepos.filter(|sp| sp.start.line > 0) {
             write!(out, " data-sourcepos=\"{sp}\"")?;
         }
         out.write_str(">")?;
@@ -408,8 +406,8 @@ pub fn toggle_task(md: &str, line: usize) -> Result<usize, String> {
         .ok_or_else(|| format!("Line {line} is not a task item"))?;
 
     // Columns are 1-based bytes; the symbol is one ASCII byte between the
-    // brackets. It must be the box comrak parsed: an item that opens with a
-    // link reference definition reports the definition's label instead.
+    // brackets. It must be the box comrak parsed, or the tick is refused
+    // rather than written over some other byte.
     let bytes = md.as_bytes();
     line_start(md, symbol.line)
         .map(|start| start + symbol.column - 1)
@@ -975,15 +973,15 @@ fn main() {}
         assert!(toggle_task("    - [ ] x\n", 1).is_err());
     }
 
-    /// comrak reports the box of an item that opens with a link reference
-    /// definition at the definition's label. The byte there must agree with
-    /// the box comrak parsed, and be followed by `]`, or the tick is refused.
+    /// An item that opens with a link reference definition has its box on the
+    /// line after it. comrak reports the box there, not at the definition's
+    /// label, so that is the byte the tick is written to.
     #[test]
-    fn toggle_task_refuses_a_reference_label_for_the_box() {
-        assert!(toggle_task("- [x]: /u\n  [ ] a\n", 1).is_err());
-        assert!(toggle_task("- [X]: /u\n  [ ] a\n", 1).is_err());
-        assert!(toggle_task("- [xy]: /u\n  [x] a\n", 1).is_err());
-        assert!(toggle_task("- [X] a\n", 1).is_ok());
+    fn toggle_task_finds_the_box_after_a_reference_definition() {
+        assert_eq!(toggle_task("- [x]: /u\n  [ ] a\n", 1), Ok(13));
+        assert_eq!(toggle_task("- [X]: /u\n  [ ] a\n", 1), Ok(13));
+        assert_eq!(toggle_task("- [xy]: /u\n  [x] a\n", 1), Ok(14));
+        assert_eq!(toggle_task("- [X] a\n", 1), Ok(3));
     }
 
     #[test]
@@ -1190,8 +1188,8 @@ fn main() {}
     }
 
     /// The estimate may overcharge, never undercharge: each of these tables
-    /// is padded by comrak, through a quote, a list, CRLF, a bare CR, escaped
-    /// pipes and the spacing characters only tables treat as space.
+    /// is padded by comrak, through a quote, a list, CRLF, a bare CR and
+    /// escaped pipes.
     #[test]
     fn table_cost_never_undercounts_padding() {
         for md in [
@@ -1200,7 +1198,7 @@ fn main() {}
             "|a|b|c|\r|-|-|-|\rx\r",
             "> |a|b|c|\n> |-|-|-|\n> x\n",
             "- i\n\n  |a|b|c|\n  |-|-|-|\n  x\n",
-            "a|b|c\n-\x0b|-|-\n\\|\\|x\n\\\\|\\\\|x\n",
+            "a|b|c\n-|-|-\n\\|\\|x\n\\\\|\\\\|x\n",
         ] {
             let arena = Arena::new();
             let root = parse_document(&arena, md, &options(md));
@@ -1208,9 +1206,12 @@ fn main() {}
                 .descendants()
                 .filter(|n| {
                     let d = n.data.borrow();
+                    // A padded cell starts past the end of its row.
                     matches!(d.value, NodeValue::TableCell)
                         && n.first_child().is_none()
-                        && d.sourcepos.start.column == d.sourcepos.end.column
+                        && n.parent().is_some_and(|row| {
+                            d.sourcepos.start.column > row.data.borrow().sourcepos.end.column
+                        })
                 })
                 .count();
             assert!(padded > 0, "{md:?} is not a padded table");
@@ -1225,12 +1226,18 @@ fn main() {}
     }
 
     /// Repeated headings get comrak's own ids — `a`, `a-1`, stepping past an
-    /// `a-2` the document wrote itself — in markup byte for byte comrak's, and
-    /// in linear time: 20,000 identical headings took 10 s.
+    /// `a-2` the document wrote itself, and `-1`, `-2` for headings with nothing
+    /// to make a slug of — in markup byte for byte comrak's, and in linear time:
+    /// 20,000 identical headings took 10 s.
     #[test]
     fn repeated_headings_get_comraks_ids_quickly() {
         let md = "# a\n# a-2\n# a\n## A\n# a\n\n# *Emph* & `code`\nSetext\nheading\n===\n";
         assert_eq!(render(md), comrak::markdown_to_html(md, &options(md)));
+        let empty = "#\n\n#\n\n# !\n\n# -1\n\n#\n\n# -2\n\n# -1\n";
+        assert_eq!(
+            render(empty),
+            comrak::markdown_to_html(empty, &options(empty))
+        );
         assert_eq!(
             render(KITCHEN_SINK),
             comrak::markdown_to_html(KITCHEN_SINK, &options(KITCHEN_SINK))
```

   What each part is for: the import and the `enter` signature (row 1); the empty-slug lines
   in `enter` and the new `empty` assertion (row 5); the two spacing sets and the `row_cells`
   comment (rows 4 and 6); the `toggle_task` comment and the renamed test (row 2); the test's
   sample, its doc comment and how it spots a padded cell (rows 3 and 4).
5. Gates, each from the repo root, output quoted in the report:
   - `cargo fmt --manifest-path src-tauri/Cargo.toml --check` exits 0.
   - `cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets --locked --
     -D warnings` finds no issues.
   - `cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked` prints one
     `test result:` line (the crate is one binary, with no doc tests), and it says `218
     passed; 0 failed`. `main` has 218 tests today; if it has gained one by then, say so and
     ask.
6. One commit, local:

   ```
   chore: bump comrak to 1.2 and tauri to 2.12.7, from Dependabot's #28

   The heading ids, the table guard and three tests follow comrak 1.2.
   notify stays on 8: its 9.0 is a change of its own.
   ```

   The `chore:` prefix is the release skill's rule for a redone bump. It keeps this off the
   release page, the changes a reader can see included (rows 2 and 7 to 11).

## Task 2: change review

The main session reviews the commit against this plan, fixes what it finds (each fix its own
local commit) and reviews again, until a pass finds nothing. A finding that needs a decision
goes to the owner at once, so the next pass reviews the answer. Findings that are skipped, and
limits, go on the list for Task 4.

## Task 3: the three platforms

Each step on the owner's go.

1. `git push origin main:walk/comrak-1.2`. The branch then holds local `main`: the bump, this
   plan's commit, and the `docs:` commit `3e4eff1` that is not on origin yet.
2. `gh workflow run ci.yml --ref walk/comrak-1.2`. `ci.yml` has a `workflow_dispatch` trigger
   (`ci.yml:21`); it has not been run by hand in this repo before (`gh run list --workflow
   ci.yml --event workflow_dispatch` is empty), so that it runs on a branch is *from knowledge,
   not tried here*. Pass: the three jobs succeed (expected names, as on pull request #28:
   `check / windows-latest`, `check / macos-latest`, `check / ubuntu-22.04`). If the run cannot
   be started on the branch: stop and ask.
3. Walks, on all three platforms (ruling 1). On each peer, a debug build of the branch,
   driven as the drive-app skill says. Each step passes or fails on what is written; a peer reports what it
   saw for each, and stops at a failure.
   - **S1, render:** `examples/kitchen-sink.md` open. Pass: the page has an `<h1>`, a
     `<table>`, a `<pre>` and a task-list checkbox, and a click on a heading's link icon
     puts that heading at the top of the view.
   - **S2, write-back:** a scratch copy of it. Tick an unticked task box. Pass: a diff of
     the scratch copy against `examples/kitchen-sink.md` shows that one line and no other, its
     `[ ]` now `[x]`. Then read `data-sourcepos` off the page's first, a middle and its last
     heading. Pass: for each, the file's line of that start number is that heading's line. It
     is the line the copy-section button sends back (`app.js:5719`); the clipboard itself is
     not read.
   - **S3, ids:** a scratch document of three lines, `#`, a blank line, `#`. Pass: the two
     headings have the ids `user-content--1` and `user-content--2` (ruling 2).
   - **S4, images:** a scratch folder holding copies of `examples/img/icon.png` and
     `examples/img/width-medium.svg`, a second copy of the latter named `upper.SVG`, and a
     document that shows all three. Pass: the first two have a natural width above 0. Report
     the third's; it is the one case this bump is read to change.
   - **S5, events:** with S2's scratch copy the open document, append a line to it on disk.
     Pass: the page shows that line within 3 s.
     With the scratch folder of S4 open in the sidebar (the drive-app skill says how a folder
     is opened), create `new.md` in it. Pass: its row appears within 3 s.
   - **S6, two windows:** in the first window, `invoke("open_window", { path })` with S4's
     document; S2's scratch copy stays open in the first. In the second window (the skill's
     *Several windows* note says how to pick it), `invoke("step_doc_zoom", { dir: 1 })`. Pass:
     within 3 s `state.docZoom` in the first window reads the number that call returned. The
     zoom is the setting used because it is sent to every window (`main.rs:1368-1374`); a
     theme change is not (`set_theme`, `main.rs:1326`). It is saved to `config.json`, which
     the skill's restore puts back. Then `appWindow.close()` in the second. Pass: S5's first
     half passes again in the first.

   Not walked on any platform: the macOS relaunch after an update, which needs a published
   update.

## Task 4: triage

With the owner, one item at a time, before anything reaches `main` on origin:

1. The `MAX_DETAILS` guard: what it was made for is gone in 1.2 (row 7). Keep it or remove
   it. Until that is ruled, the comments that explain it (`render.rs:28-30`, `:118-119`,
   `:1257-1258`, numbered as on `main` before Task 1: the comment above the two limits, and the doc
   comments of `details` and of the test `a_description_list_past_the_limit_reads_as_text`) describe the
   old comrak. Apart from that ruling: the timing in the comment at
   `render.rs:28-30` ("About a third of a second each at the limit") matches neither version
   (*The size limits, re-measured*).
2. A paragraph followed by a line holding only `:` or `~` is now a description list (row 7).
3. `- [x]**b**` is no longer a checkbox (row 8).
4. A reading place saved on a list item may not restore once after the update (row 12).
5. On macOS the app may relaunch behind other windows after an update (*tauri*).
6. The `comrak` changes that were read and not run (autolinks, footnotes, `~` runs, front
   matter, nesting).
7. The two worst cases the limits allow render 8–15% and 15–23% slower in an optimised build
   (*The size limits, re-measured*).
8. `comrak`'s unused command line features, which bring in `unicode-width` with this bump
   (*Found on the way*).
9. The licence list is off, and this bump moves it further (*The licence list*).
10. `notify` 9 (*notify 9, out of scope*). Proposed: defer, reopening when its pull request is
    next taken up, with the measurement on the Mac as the first step.
11. Any finding from Task 2 or Task 3.

An item ruled "fix it" goes back through Task 2, and through Task 3 again if it changes
anything under `src-tauri` or `src`.

## Task 5: package and land

Each step on the owner's go.

1. `git fetch`. `origin/main` is still `5e1c08a`, and `gh pr view 28 --json state,headRefOid`
   still says `OPEN` and `542155e`. Otherwise stop and ask.
2. If Task 2 or Task 4 added fix commits: squash them into Task 1's commit, so one `chore:`
   commit holds the bump. Rehearse in a throwaway worktree first, and check `git diff` between
   the rehearsed tip and `main` prints nothing. Keep a local backup branch at the old tip
   before moving `main`; deleting it afterwards is its own ask. `docs:` commits stay their own.
   Check the squashed commit's message against the commit rules again: one line for each
   topic it now holds.
3. The tree that lands must be the tree Task 3 ran on: `git diff origin/walk/comrak-1.2 main --
   src-tauri src` prints nothing. If it differs, stop and ask: Task 3 then runs again on the
   new tree, from a fresh branch name (`walk/comrak-1.2b`), since a squashed `main` is no
   fast-forward of the old walk branch and that branch is not force-pushed.
4. `git push origin main`. It carries the bump, the plan's commit and `3e4eff1`. GitHub's
   "Changes must be made through a pull request" notice is expected; the push still lands. The
   CI run on `main` passes.
5. Delete `walk/comrak-1.2` on origin, and `walk/comrak-1.2b` if step 3 made one; each is its
   own ask.
6. Pull request #28 is left to Dependabot. After its next run, report what it did with it
   (expected, not verified: it rewrites it to `notify` alone). Closing it by hand is its own
   ask.

## Task 6: close out

- `open-items.md`, and `closed-items.md` for a limit accepted with no reopen trigger: the
  entries Task 4 leaves. In `open-items.md`, in "Inside an AppImage, the restart after an
  update is the app's own copy of Tauri's", the sentence "It copies six lines of Tauri
  2.12.5" says 2.12.7 and the accepted date stays (*The AppImage restart arm*).
- Archive this plan to `docs/archive/plans/` with a status line giving the commit, the CI runs
  and the walk results.
- Each peer removes its worktree once the walk branch is deleted, on the owner's go there.
- One `docs:` commit, local; pushed on the owner's go.

## Execution

Serial. Stop and ask on:

- A `cargo update` giving a different set of packages, or a version other than the three named.
- A `numstat` check that differs.
- Any gate failing, or the test line not saying `218 passed`.
- `origin/main` or pull request #28 having moved.
- The CI run on the branch failing or not starting; any walk step failing.

## Risks

- **Read, not run.** The `tauri` changes and part of the `comrak` ones rest on a reading of the
  source diffs by sub-agents (*Findings* marks each). The smoke in Task 3 is the only run of
  the `tauri` changes outside the test suite.
- **Windows only, so far.** Every measurement here was made on Windows. `comrak` has no
  platform code, so the render is expected to match elsewhere (*reasoned*); Task 3's CI run is
  what shows the tests pass on macOS and Linux.
- **Optimised timings stand in for the release build.** The release profile adds link-time
  optimisation and one codegen unit, which were not built here. The size of the release binary
  with comrak 1.2 was not measured either.

## Choices made in this plan

Each was clearly the better option to the main session.

- **The byte check in `toggle_task` stays** (row 2), though no known input trips it now: it is
  what stands between a wrong report from comrak and the user's file.
- **The test spots a padded cell by "starts past the end of its row"**, not by "ends before it
  starts": a cell that is empty in the source also ends before it starts. Seen in the
  600,000-document run.
