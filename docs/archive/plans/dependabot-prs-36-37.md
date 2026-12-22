# Dependabot PRs #36 and #37 Plan

> **Status (2026-12-22):** executed in full. Both were merged at their reviewed heads with the admin
> bypass: #37 as `20d0768`, #36 as `2ee1f48`. After the first merge `main`'s files equalled #37's
> head, and after the second its tree was the trial merge's. CI passed on all three platforms after
> each merge (runs 50980694156 and 50982773483). Rulings: 1 A (dry run at once), 2 A (no walk).
> Release dry run 50990987775 on `2ee1f48` passed on all three platforms: the new action made the
> draft, the run checked it against `dist/` and deleted it, and no `dry-run-` draft or tag is left.
> The session approved the `signing` environment at the owner's word. The plan review took thirteen
> passes by an independent reader (16, 12, 10, 8, 2, 4, 3, 4, 1, 0 findings, then 2, 1, 0 after the
> rulings were written in). After pass 2 the comparison was run again with the harness pinned to the
> app's own dependency versions; the counts did not change. Triage, 2026-12-22: all seven items
> accepted as recommended; five entries in `closed-items.md` and `open-items.md`, and a dated line
> under closed item #46. No item awaits a ruling.

**Goal:** land the two open Dependabot bumps on `main` as Dependabot made them: `comrak` 1.4.0 with
`serde` 1.0.230 (#37), and the `softprops/action-gh-release` pin for 3.0.6 (#36).

**Spec:** the owner asked for a plan to merge both, with a review and a check for potential issues
first, and a fix where one is needed (2026-12-22).

**Result of that check:** nothing found that blocks #37, and nothing in it needs a fix, so it is not
redone locally. It also takes the app off a `serde` version that was withdrawn upstream. Nothing
wrong was found in what was read of #36 (the action's lockfile and its built bundle were not
read). It owes a Release dry run, and a newer release of the same action is already out: ruling 1.

## Findings (measured 2026-12-22 on Windows 11, `main` at `7fdcc3a`)

Both PRs are one commit on `7fdcc3a` (`git log` of each fetched head), touch different files, and
pass `check` on windows-latest, macos-latest and ubuntu-22.04. No Dependabot alert is open.

| PR | Reviewed head | Files |
|---|---|---|
| #37 | `072ef9ad1c5808a3c6bc2eca30a4d55fbfb7575f` | `src-tauri/Cargo.lock`, eight changed lines |
| #36 | `58de4bfa906bc079a386c2fe01f29bd4bc4b1c94` | `.github/workflows/release.yml`, one changed line |

A trial merge of the two heads has the tree `de634b5ad422c9e7b08d8b4c6f5e2931ea195144` (kept as
`refs/review/trial36-37`).

### #37: where the crates come from

| Crate | Published | By | Yanked | Needs Rust | Licence |
|---|---|---|---|---|---|
| `comrak` 1.4.0 | 2026-12-09 | `kivikakk` | no | 1.89 | BSD-2-Clause |
| `serde`, `serde_core` and `serde_derive` 1.0.230 | 2026-12-08 | `dtolnay` | no | 1.71 | MIT OR Apache-2.0 |

All four lockfile checksums match crates.io, and each entry names the crates.io registry as its
source. The eight changed lines are the four versions and their checksums. No crate is added or
dropped and no entry's dependency list changes, so the licence table needs no recount. The licence
strings are the ones crates.io gives for the versions before.

**`serde`, `serde_core` and `serde_derive` 1.0.229, which `main` and the released 1.9.7 lock, were
yanked on crates.io on 2026-12-08**, about 26 minutes after 1.0.230 was published there (from the
time crates.io last changed each record). The yank carries no message and the maintainer has
given no reason (issue 3141 in `serde-rs/serde` asks, and was closed without one). 1.0.230's
notes list two changes: the derive attribute below, and a declared compiler version brought in
line with `serde_derive`'s. No Dependabot alert is open for it; other advisory lists were not
searched. A yanked version still builds from a lockfile, as CI run 49863826957 and Release run
49863841036 did on 2026-12-16; it only cannot be picked by a new resolve. #37 moves all three to
1.0.230. A revert of #37 would put the yanked versions back.

### #37: comrak 1.3.0 to 1.4.0

The app's own `render.rs`, as it is on `main`, was built against each version, with every crate
comrak depends on at the version the app's lockfile has (but serde in the 1.3.0 build, where
cargo refuses the yanked 1.0.229), and the two outputs compared: the HTML,
the title, and what `toggle_task` and `section` return per line (the first 400 lines as split at
`\n`, files under 60 KB).

| Input | Documents | Different |
|---|---|---|
| This repo's Markdown files (174) and the Markdown files in the local crate sources (1,807) | 1,981 | 0 |
| Generated documents, each ending in a line ending | 1,000,000 | 3,224 |
| Generated documents, ending anywhere | 1,000,000 | 38,838 |
| Generated documents behind one of six front-matter openings | 300,000 | 108,603 |
| Front-matter shapes: eight opening lines, seven bodies, seven closing lines, six continuations, with `\n` and `\r\n`, with and without a blank line first | 9,408 | 936 |
| Every numeric entity from 0 to `0x110010`, in three spellings, with samples of malformed and named ones and of nesting to 1,000 levels (HTML and title only) | 3,342,479 | 0 |

The generated documents are up to 40 pieces long, one in ten up to 400, drawn from Markdown's
marks, entities, links, raw HTML and line endings. Eight pieces were added for this release: a link
definition with a title and text after it, a bare title, `---` with a space or a tab after it, a
shortcode, `![`, `[!NOTE]` and `[[`.

Each differing document of the three generated runs was rendered again with one cause taken out
at a time: a line ending added at the end, NUL replaced by a letter, a paragraph put before the
first line. With all three taken out, the two versions disagree on 32, 32 and 11 documents, and
each of those 75 was then checked by program: in 70 the only difference is a `title` attribute
(change 4), and in 5 the older version nests a link in a link and the newer does not (change 5).
So every difference falls to one of five changes, all of them in comrak's release notes. For the
groups below that were sorted and not checked one by one (NUL, front matter, and documents with
more than one cause) that rests on the sorting: the versions agree once the cause is taken out.
"The same" here means the HTML and the title, `data-sourcepos` values apart.

1. **A code fence left open at the very end of a file, with no line ending after the last line.**
   The code now ends in a line ending, as the code of every other block does. 35,614 of the 38,838.
   For all 35,614, 1.4.0 renders the document as 1.3.0 renders it with a line ending added.
2. **A NUL character beside an emphasis or strikethrough mark** counts as the replacement character
   it is shown as, so `a*` NUL `*b` is no longer emphasis. 3,173 and 2,963 in the first two
   generated runs: the documents on which the versions agree once NUL is a letter. Three were read.
3. **Front matter now ends at the first `---` line after the opening one, and either line may end
   in spaces or tabs.** Before, both lines had to be `---` exactly, with at least one line between
   them; a closing line that did not qualify was passed over, and the search ran on to a later
   `---`. This cuts both ways (measured):
   - **More is hidden** where the old rule found no front matter: front matter whose `---` lines
     end in a space or a tab, or with nothing between them. It was a rule and a heading, or two
     rules.
   - **More is shown** where the old rule passed over a first closing line and ran on to a later
     one. `---`, `a: b`, `--- `, `text`, `---`, `more` showed only `more` and now shows `text` too;
     the same with `---` on the first two lines.

   All 936 in the shapes table are of the first kind: the opening and the closing line are `---`
   with or without spaces or tabs after, the opening is the first line, and either one of them has
   a space or a tab or the body is empty. No other shape in that table changed: `----`, a `---`
   after a space, `--- x`, `+++`, a closing `...`, a blank line first, and plain `---` lines round
   a body. The table has no document with a second `---` line further down, so the second kind is
   not in it; it was measured with five documents made for it. In the first two generated runs
   the 18 and 17 documents of this group all open with a `---` line that ends in a space or a tab
   (checked by program); in the third run every document opens with a `---` line, with or
   without a space or a tab after it, as it was made to. Of the first 3,000 of that run's
   group, 2,997 show less text on 1.4.0 and 3 show more. The title and `section` follow the front
   matter: a heading it used to make is gone, or one it used to hide is back. `toggle_task` or
   `section` differ in seven documents in each of the first two runs, all read and all of the
   first kind; in 528 of the shapes; and in 50,381 of the documents behind a front-matter
   opening, which were not read one by one.
4. **A title on the line below a link definition's address, with more text after it on that
   line**, is no longer taken as the title, so the link has no tooltip. The line was, and is,
   shown as a paragraph too. A title on the address's own line is as before.
5. **A link inside a link**, after an unmatched `[`, is no longer made; the outer brackets are text.

Documents that need more than one of the first three causes taken out before the versions agree
are 1, 212 and 3,975 in the three generated runs; they were not read one by one. In no document
do the two versions differ only in `data-sourcepos`.

No code of the app reads front matter itself: `render.rs` only sets comrak's option, and `app.js`
has no code for it (searched). `splitLines` in `app.js` already gets a final line ending from every
closed code block (read, not run).

The release's other changes are in the CommonMark and XML writers, or behind options the app
leaves off: `leave_link_reference_definitions`, `grid_table_width_unit`, shortcodes and alerts
(read from the changelog and the options in `render.rs`).

Render times, three runs each, 1.3.0 timed before and after 1.4.0. The build used the release's
`opt-level` and none of its other settings (link-time optimisation among them), so compare the
columns with each other, not with figures recorded elsewhere:

| Document | 1.3.0, before | 1.4.0 | 1.3.0, after |
|---|---|---|---|
| 4 MB of `*a* ` | 1,331 to 1,424 ms | 1,254 to 1,341 ms | 1,226 to 1,252 ms |
| A table near the padding limit | 189 to 192 ms | 188 to 206 ms | 189 to 190 ms |
| `[^1]` a million times | 750 to 794 ms | 718 to 747 ms | 723 to 736 ms |
| 4 MB of plain paragraphs | 90 to 95 ms | 91 to 97 ms | 92 to 95 ms |
| 60,000 link definitions | 43 to 45 ms | 44 to 45 ms | 43 to 44 ms |
| 4,900 details under one term | 4 to 5 ms | 4 ms | 3 to 4 ms |

No size limit needs moving.

### #37: serde 1.0.229 to 1.0.230

Read from the upstream diff of the two tags (28 commits; every changed file under the three
crates' `src/` and their build scripts), not measured. The oldest supported compiler goes up to
Rust 1.71, and the switches for older compilers are deleted, none of which a current compiler set.
Format strings are rewritten to give the same text. The one change to generated code: the derive no
longer puts `automatically_derived` on the inherent impl it writes for a `remote` type. Nothing in
the diff changes what is written or read. The app's tests pass on #37's head.

### #37: gates

`cargo test --workspace --locked` on #37's head, Windows: 219 passed. Its CI ran clippy and the
tests on the three platforms, and the format check on Linux, the one place `checks.yml` runs it.

### #36: the `action-gh-release` pin, `88b7839` (3.0.5) to `76df9a0` (3.0.6)

- The new pin is on the action's `master` (`behind` it), and the tag `v3.0.6` points at it. The
  release is from the account that made the action's twelve newest releases, 3.0.5 included, the
  pin Release run 49863841036 published 1.9.7 with.
- Seventeen upstream commits. No file under `src/` changes; the changelog says "maintenance release
  with updated dependencies". The built `dist/index.js` is regenerated, so what runs does change.
  Of its runtime dependencies only `glob` moves, and by a major version, 14 to 15 (the action's
  `package.json`; what else moved in its lockfile was not read), and
  the action's README speaks of "`files` globs", so this is what expands `files: dist/*` (not
  traced in its source). `glob`'s changelog for 15 lists a new directory walker, removed stream
  functions and fixes for symbolic links under `**`; nothing about a plain `dir/*` pattern (read).
- The action is used once, in the `publish` job (`release.yml:560`). The PR's checks never run that
  job, so by the release skill a Release dry run comes before the next tag: before the tag, not
  at once after the merge. A dry run needs the
  `signing` environment, which only `main` and `v*` tags may use, so it can only follow the merge.
  It builds and signs all three platforms, makes a draft release, checks the draft's files against
  `dist/` and deletes it.
- **3.1.0 of the same action is already out** (2026-12-19). It rewrites the upload path: 35 files,
  `src/github.ts` alone +273 and −566 lines. Its release notes say that two files that would upload
  under one name now fail the step, and that uploads are checked before a draft is published.
  `dependabot.yml` says weekly and names no day; its last five runs opened PRs on Thursdays at about
  18:54 UTC (2026-11-19 to 2026-12-17), so the next is expected on 2026-12-24. A PR for 3.1.0 is
  expected then, in place of #36 or after it (how Dependabot is known to work, not checked).

### What fires in the open items

- No reopen trigger in `docs/open-items.md` names a comrak or serde bump (searched). The triggers on
  the next `notify`, Tauri and highlight.js bumps are not touched.
- **A closed item's trigger fires.** `docs/closed-items.md`, "#46: an action bump on the publish
  path first runs on a real tag", says to reopen when a Dependabot bump touches
  `softprops/action-gh-release`. #36 does. What it asks for is a dry run of the Release workflow
  before that action meets a real tag. When it fired for 3.0.5, the owner ruled that the dry run
  is made at once, not at the next release (`docs/archive/plans/dependabot-prs-31-33.md`,
  2026-12-04).
- The release skill's dry-run rule fires for #36 too, as above.
- #37 changes the shipped runtime, so by the release skill the owner rules on a walk: ruling 2.

### Found on the way, in neither PR

A document whose first line is a `---` rule shows nothing down to its next `---` line: the lines
between are read as front matter. Measured on both versions with a rule, a paragraph, a rule and
a second paragraph: only the second paragraph is shown. 1.4.0 moves where this happens (change
3): it now also happens when either of the two lines ends in spaces or tabs, and when nothing
lies between them, which were two rules; and it now stops at the first such line, where it
could run on to a later one. It is not in `docs/open-items.md`. For triage.

### Not measured

- The app running in a window on #37. The HTML it would show was compared; the webview was not run.
- `comrak` 1.4.0 on macOS and Linux beyond CI's tests.
- The Release workflow on #36's pin, until its dry run.
- The serde change, beyond the tests.
- Why serde 1.0.229 was yanked: no reason is given upstream.

## Rulings

**Ruled 2026-12-22:** 1 A (merge #36 and run the dry run at once) and 2 A (no walk for #37). Task 1
runs without its step 0, and Task 2 and Task 3 both run. In Task 4 step 2, each item that names a
ruling applies only where it names 1 A or 2 A.

1. **#36 and its dry run.** 3.0.6 brings no fix or feature the workflow needs; what it changes is
   the libraries built into the action.
   **A.** Merge #36 and run the dry run at once (Task 2 and Task 3), as ruled for 3.0.5 on
   2026-12-04. A break in making the draft or uploading its files shows now; publishing itself is
   never rehearsed. Costs a signed build of all three platforms and an approval; the 3.1.0 PR
   then owes another.
   **B.** Merge #36 and leave the dry run to the next release, where the release skill's step 1
   already asks for it (Task 2 only). Costs nothing now. If the 3.1.0 PR is merged before that
   release, one dry run covers both. A break shows only then, and the way back at release time
   is to put the 3.0.5 pin back.
   **C.** Leave #36 open and untouched, and review the 3.1.0 PR when Dependabot opens it. Nothing
   merges now. What is taken later is the larger, newer change, with no small step before it.
   Recommended: A. It is what the owner ruled last time, and it has a use of its own here: with
   3.0.6 rehearsed, a failure in the 3.1.0 rehearsal points at 3.1.0's rewrite and not at the new
   `glob`. B is the cheaper choice if two dry runs within days are not wanted.
2. **Whether #37 is walked in the running app.**
   **A.** No walk. The app is then not run in its window on the new comrak and serde before they
   are on `main`. A release makes no walk either: unless another change is walked first, the two
   can ship without having run in the app's window.
   **B.** A short walk on the Windows VM before the merge (Task 1 step 0). Costs the owner opening
   the VM's session, and a debug build there.
   Recommended: A. The 1,981 real documents render the same, and the serde change does not alter
   behaviour (read). Four of the five changes are fixes to rare input. The third is a fix for
   real front matter, and for a document that opens with a `---` rule it moves what is hidden:
   more in some shapes, less in others ("Found on the way"). A walk would show nothing about
   that which the comparison does not.

Both merges use the admin bypass, as ruled for #34 and #35
(`docs/archive/plans/dependabot-prs-34-35.md`, ruling 1 A): the PRs are blocked only by the
ruleset's one approving review. The go to execute, each merge, the dry run and the push in Task 4
are each asked for at that moment.

## Task 1: merge #37

Under ruling 2 B the walk in step 0 comes first, on the owner's go for the walk, and its result
goes to the owner with the ask to merge. Under ruling 2 A there is no step 0. Steps 1 to 5 are on
the owner's go for the merge.

0. The code is on origin already, as the PR's own branch, so no `walk/*` branch is pushed. One
   self-contained, report-only brief to `md-viewer-win`, with the `drive-app` skill, at
   `pull/37/head` (`072ef9a`): a sample document with the five changes and
   `examples/kitchen-sink.md` open and render; front matter with a trailing space is hidden and
   the tab's tooltip names the first heading (the tab's label is the file name); a code block left
   open at the end of the file shows its code; a task box still toggles; no console error.
   `docs/open-items.md` holds no trigger that a Windows walk of rendering fires (searched for
   "walk": the three found wait on Linux launches, on real drags on the Linux VM, and on a macOS
   file picker). A failure returns to the owner before any merge.
1. `git fetch origin`. Stop if `origin/main` is not `7fdcc3a`, or if
   `gh pr view 37 --json state,headRefOid,mergeable` does not give `OPEN`, the reviewed head and
   `MERGEABLE`. On `UNKNOWN`, ask again, up to a few minutes, until it settles.
2. `gh pr merge 37 --rebase --admin --match-head-commit 072ef9ad1c5808a3c6bc2eca30a4d55fbfb7575f`
3. `git fetch origin`. `git diff 072ef9a origin/main` prints nothing.
4. The CI run on `main` passes on all three platforms. A push while it runs can cancel it.
5. `git merge --ff-only origin/main` on local `main`. This plan is not committed before then, so
   local `main` has nothing of its own.

## Task 2: merge #36 (rulings 1 A and 1 B)

On the owner's go for the merge. Under ruling 1 C this task and Task 3 are skipped, and #36 stays
as it is.

1. `git fetch origin`. `origin/main` is still the commit Task 1 left. `gh pr view 36 --json
   state,headRefOid,mergeable,title,statusCheckRollup` gives `OPEN`, the reviewed head and
   `MERGEABLE`; just after a merge GitHub can answer `UNKNOWN`, so ask again, up to a few
   minutes, until it settles. A PR that Dependabot has closed: stop. If Dependabot has rebased
   it, fetch the new head (`git fetch origin pull/36/head`) and compare it with the reviewed one:
   `git diff 58de4bf FETCH_HEAD -- .github/workflows/release.yml` prints nothing, and
   `git diff --stat origin/main...FETCH_HEAD` names that one file. Both, and three passed checks
   (wait for checks still running to finish): use the new head. A title that names another
   version, or anything else: stop.
   If GitHub refuses the merge as out of date, ask the owner before commenting
   `@dependabot rebase`, then repeat this step.
2. `gh pr merge 36 --rebase --admin --match-head-commit <that head>`
3. `git fetch origin`. `git rev-parse 'origin/main^{tree}'` gives the trial merge's tree,
   `de634b5ad422c9e7b08d8b4c6f5e2931ea195144`.
4. The CI run on `main` passes on all three platforms. `git merge --ff-only origin/main`.

## Task 3: rehearse the release (ruling 1 A only)

1. On the owner's go, the dry run. First `git fetch origin`: `origin/main` is still the commit
   Task 2 left. Then `gh workflow run release.yml --ref main`. The run's head is that commit. The
   ask covers the approval of `signing` too, given by the release skill's CLI call once the only
   pending deployment is `signing` and `current_user_can_approve` is true.
2. The run passes, *Check and delete the dry-run draft* included. Afterwards `gh release list`
   shows no `dry-run-` draft and `git ls-remote --tags origin` no `dry-run-` tag.
3. A dry run that fails in the action: stop and ask. The way back is below, and no tag goes out
   on the new pin.

Under ruling 1 B no dry run is made here. The release skill's step 1 asks for one at the next
release, from `git diff <last tag> -- .github/workflows/release.yml`; the backlog entry in Task 4
says the same.

**The way back**, for either merge: `git revert` of that one commit, with a subject that keeps
its `ci:` or `chore:` prefix so that it stays off the release page, pushed on the owner's go.
A revert of #37 puts the yanked serde versions back. Once a later bump of the action sits on top
of #36, a revert of #36 conflicts on the same line; the way back is then a commit that restores
the 3.0.5 pin.

## Task 4: triage and close out

1. Review what landed against this plan, until a pass finds nothing.
2. Triage with the owner, one item at a time. With no trigger an accepted item goes to
   `docs/closed-items.md` › *Accepted limits*; with one, to `docs/open-items.md` › *Accepted
   limits*; a deferred one to `docs/open-items.md` › *Deferred*. Recommended:
   - The five visible changes in comrak 1.4.0: accept, no trigger.
   - What was not run for #37: the app in a window (if ruling 2 is A), comrak 1.4.0 on macOS and
     Linux beyond CI's tests, and the serde change beyond the tests. Accept, no trigger.
   - A leading `---` rule read as front matter. Accept, with the trigger: a report of a document
     whose opening lines are missing.
   - Under ruling 1 B, the Release workflow was not run on #36's pin. Accept, with the trigger:
     the dry run before the next tag.
   - Why serde 1.0.229 was yanked is not known, and no advisory list but Dependabot's was
     searched. Accept, no trigger: after #37 `main` no longer holds that version.
   - Under ruling 1 A or 1 B, the action's lockfile and built bundle were not read. Accept, no
     trigger: the dry run is what tries the bundle, and it is owed under both.
   - Under ruling 1 A or 1 B, a dry run makes a draft and never publishes, so publishing with the
     new pin first happens on a real tag. Accept, no trigger: it is how the rehearsal is built,
     and closed item #46 records it.
   - Closed item #46 gets a dated line, as it did on 2026-12-04: under ruling 1 A the dry run's id
     and result, under 1 B that the dry run is owed before the next tag, under 1 C nothing.
   - Under ruling 1 C, #36: defer, with the trigger: Dependabot's PR for 3.1.0, or the next
     release's check for Dependabot PRs, whichever comes first.
3. Show the owner the exact backlog text before writing it.
4. Move this plan to `docs/archive/plans/` with a status line: the commits, the CI runs, the dry
   run if there was one, and the rulings. One commit with the entries:
   `docs: record the Dependabot bumps #36 and #37` (under ruling 1 C:
   `docs: record the Dependabot bump #37`). An independent review of that commit comes before the
   ask to push.
5. Remove the review's worktree (`wt37` in the session's scratch folder) and the local
   `refs/review/pr36`, `refs/review/pr37` and `refs/review/trial36-37`.
6. On the owner's go, push that commit. It changes `docs/` only, so no CI run follows. Deleting a
   merged PR's branch on origin, if it is still there, is its own ask.

## Stop and ask

A head or `origin/main` that has moved other than as Task 2 step 1 allows; a merge GitHub refuses;
a diff or a tree that is not the one named; a CI run or a dry run that fails.
