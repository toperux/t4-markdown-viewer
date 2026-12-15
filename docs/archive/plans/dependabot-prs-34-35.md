# Dependabot PRs #34 and #35 Plan

> **Status (2026-12-15):** both merged at their reviewed heads with the admin bypass: #34 as
> `e01e838`, #35 as `176896f`. `main` then equalled a trial merge of the two heads. CI passed on
> all three platforms after each merge (runs 49525046288 and 49525501605). Rulings: 1 A (admin
> bypass), 2 A (no walk), 3 B (the description-list guard is removed as a change with its own
> plan). One correction after the plan's review: the guard's timing had been taken on one term with
> many details, not on the many terms the guard was made for. It was taken again before ruling 3,
> and the figures below are the new ones.

**Goal:** land the two open Dependabot bumps on `main` as Dependabot made them: the
`dtolnay/rust-toolchain` pin (#34), and `comrak` 1.3.0 with `serde_json` 1.0.157 (#35).

**Spec:** the owner asked for a plan to merge both, with a check for potential issues before
any merge (2026-12-15).

**Result of that check:** nothing found that blocks either merge, and neither needs a change of
its own, so neither is redone locally.

## Findings (measured 2026-12-15 on Windows 11, `main` at `02a5a79`)

Both PRs are one commit on `02a5a79`, touch different files, and pass `check` on
windows-latest, macos-latest and ubuntu-22.04. No Dependabot alert is open.

| PR | Reviewed head | Files |
|---|---|---|
| #34 | `a78e7a1bc3bcb4b2f11fff6328a04f1eb93b276b` | `checks.yml` and `release.yml`, one changed line each |
| #35 | `88de0bc00e7001395102d9fedb5d644a001d7c07` | `src-tauri/Cargo.lock`, five changed lines |

### #34: the `rust-toolchain` pin, `683b588` to `d915a31`

- The new pin is `identical` to the action's `master`.
- Three upstream commits. They change the action's own `ci.yml` and `scripts/update-revs.sh`.
  The action's own definition does not change, so what runs here is the same.
- `checks.yml` runs the new pin on the PR. `release.yml` uses it in the `build` job, which also
  signs; that line first runs at the next dry run or tag. It is not in the `publish` job, so the
  release skill's dry-run rule does not apply. No dry run is planned, because the action's own
  definition is unchanged.

### #35: where the crates come from

| Crate | Published | By | Yanked | Needs Rust |
|---|---|---|---|---|
| `comrak` 1.3.0 | 2026-12-03 | `kivikakk` | no | 1.89 |
| `serde_json` 1.0.157 | 2026-12-07 | `dtolnay` | no | 1.71 |

Both lockfile checksums match crates.io. No crate is added or dropped, so the licence table needs
no recount: the Windows dependency tree differs in these two versions only.

### #35: comrak 1.2.0 to 1.3.0

The app's own `render.rs` was built against each version, and the two outputs compared: the
HTML, the title, and what `toggle_task` and `section` return per line (the first 400 lines,
files under 60 KB).

| Input | Documents | Different |
|---|---|---|
| This repo's Markdown files (171) and the Markdown files in the local crate sources (1,811) | 1,982 | 0 |
| Generated documents, each ending in a line ending | 1,000,000 | 0 |
| Generated documents, ending anywhere | 1,000,000 | 1,684, all for the first reason below |
| Every numeric entity from 0 to `0x110010`, in three spellings, with samples of malformed and named ones and of nesting to 1,000 levels (HTML and title only) | 3,342,479 | 3, all for the second reason below |

The generated documents are up to 40 pieces long, one in ten up to 400, drawn from Markdown's
marks, entities, links, raw HTML and line endings. `&#xE000;` was left out of them, since an
earlier run had shown that it differs. Two changes were found, both fixes the release notes list:

1. **A list marker as the very last thing in a file, with no line ending after it** (`1.` or
   `2)`), is now an empty list item. It was text.
2. **`&#xE000;`** gives that private-use character. It gave the replacement character, U+FFFD.

The release's other parser and HTML changes are behind options the app leaves off (read
from the changelog and the options in `render.rs`).

The two published advisories (GHSA-4ph3-gfgp-5p93, GHSA-3cq8-vvcj-gq29) are in the CommonMark
writer and in HEEx. The app uses neither. The release also fixes slow parsing of link reference
definitions with colliding hashes, which needs no extension; that gain was not measured.

Render times, three runs each, 1.2.0 timed before and after 1.3.0. The build used the release's
`opt-level` but not its link-time optimisation, so compare the columns with each other, not with
figures recorded elsewhere:

| Document | 1.2.0 | 1.3.0 |
|---|---|---|
| 4 MB of `*a* ` | 948 to 1,101 ms | 991 to 1,044 ms |
| A table near the padding limit | 154 to 158 ms | 156 to 165 ms |
| `[^1]` a million times | 628 to 642 ms | 623 to 639 ms |
| 4 MB of plain paragraphs | 74 to 87 ms | 72 to 78 ms |

No size limit needs moving.

### #35: serde_json 1.0.154 to 1.0.157

Read from the source diff. The change that matters is in `RawValue`, which Tauri 2.12.7 uses in
two places: when it formats a callback's JSON (`ipc/format_callback.rs`), and through
`serialize-to-javascript` 0.1.2 when it fills in its own scripts. Both call
`RawValue::from_string`.

- Reading one now takes longer: 50 MB took 5 ms before and 8 to 9 ms after.
- It refuses an object whose first key is `$serde_json::private::RawValue`, a name the app never
  writes.
- A new refusal of leading or trailing whitespace does not reach `from_string`.

Two smaller changes: `Value`'s text output is buffered, and a `true` or `false` map key is read
without consuming the key first. The app's tests pass on #35's head.

### #35: the side effect not in its title

`dirs-sys` 0.5.0 moves from `windows-sys` 0.61.2 to 0.101.0, which its requirement
(`>= 0.59.0`) allows. It finds the home and settings folders on Windows. The three functions it
calls (`SHGetKnownFolderPath`, `lstrlenW`, `CoTaskMemFree`) and the two folder ids the app needs
are declared the same in both versions. A small program on 0.101.0 returned the right home and
`AppData\Roaming` paths.

### Gates

`cargo test --workspace --locked` on #35's head, Windows: 219 passed. Its CI ran format, clippy
and tests.

### What fires in the open items

- **"The description-list size guard may no longer be needed, and its comments describe the old
  comrak"** (`docs/open-items.md`, Deferred)
  reopens at the next comrak bump. Re-measured on 1.3.0 with description lists forced on, in an optimised
  build: 5,000 terms with one detail each took 6 to 8 ms, 80,000 took 158 to 173 ms and 320,000
  took 619 to 644 ms; five other layouts were no more than a few ms slower at any size. Cost still
  grows in step with size, so what the guard was made for is still gone. Ruling 3.
- **"A tab dragged between two windows is unwalked under `windows-sys` 0.101"** does not fire. It
  waits for the next Windows walk.

### Not measured

- The app running in a window on #35. The HTML it would show was compared; the webview was not run.
- `comrak` 1.3.0 on macOS and Linux beyond CI's tests.
- The Release workflow on #34's pin. `checks.yml` runs the same pin.
- The gain from the link-definition fix.

## Rulings this plan waits on

1. **How to merge.** Both PRs are blocked only by the ruleset's one approving review.
   **A.** Merge with the admin bypass, as #31 and #32 were. **B.** Approve from the owner's account,
   then merge; the ruleset's `require_extra_approval_for_unattributed_changes` may still block it
   (not known). Recommended: A.
2. **Whether #35 is walked in the running app.** The release skill leaves this to the owner for a
   crate in the shipped app. **A.** No walk. **B.** A short Windows walk, which would also close the
   tab-drag item. Recommended: A. For comrak, the HTML is the same but for the two cases above. For
   `serde_json` and `dirs-sys`, the basis is the source diff, the small program and the tests.
3. **The description-list guard.** **A.** Leave it deferred: the entry gains the 1.3.0 measurement,
   and its trigger becomes "at a comrak bump after 1.3.0" in place of "at the next comrak bump".
   **B.** Take it up after these merges, as a change with its own plan. Recommended: B.
   Either way it stays out of this plan.

The go to execute, the merges, and the push in Task 3 are each asked for at that moment.

## Task 1: merge #34

On the owner's go for the merge. Written for ruling 1 A.

1. `git fetch origin`. Stop if `origin/main` is not `02a5a79`, or if
   `gh pr view 34 --json headRefOid` does not give the reviewed head.
2. `gh pr merge 34 --rebase --admin --match-head-commit a78e7a1bc3bcb4b2f11fff6328a04f1eb93b276b`
3. `git fetch origin`. `git diff a78e7a1 origin/main` prints nothing.
4. Wait for the CI run on `main` to pass on all three platforms before Task 2. A push while it
   runs can cancel it.

## Task 2: merge #35

On the owner's go for the merge.

1. `gh pr view 35 --json headRefOid,mergeable` gives the reviewed head and `MERGEABLE`.
   If Dependabot has rebased it, compare its lockfile with the reviewed one
   (`git diff 88de0bc <new head> -- src-tauri/Cargo.lock`). No difference and green checks: use the
   new head. Anything else: stop.
   If GitHub refuses the merge as out of date, ask the owner before commenting
   `@dependabot rebase`, then repeat this step.
2. `gh pr merge 35 --rebase --admin --match-head-commit 88de0bc00e7001395102d9fedb5d644a001d7c07`
3. `git fetch origin`. `git diff 02a5a79 origin/main --stat` names three files: the two workflows,
   one changed line each (shown as 2), and `src-tauri/Cargo.lock`, five changed lines (shown
   as 10).
4. The CI run on `main` passes on all three platforms.
5. `git merge --ff-only origin/main` on local `main`. This plan is not committed before then, so
   local `main` has nothing of its own; its first commit is the one in Task 3.

**The way back**, for either: `git revert` of that one commit, pushed on the owner's go.

## Task 3: triage and close out

1. Review what landed against this plan, until a pass finds nothing.
2. Triage with the owner, one item at a time. Recommended: accept each. With no trigger, it goes to
   `docs/closed-items.md` › *Accepted limits*; with one, to `docs/open-items.md` › *Accepted
   limits*.
   - The two visible changes in comrak 1.3.0.
   - What was not run for #35: the app in a window (if ruling 2 is A), comrak 1.3.0 on macOS and
     Linux beyond CI's tests, and the gain from the link-definition fix.
   - The Release workflow was not run on #34's pin. Trigger: the next Release dry run or tag.
3. Update the description-list entry in `docs/open-items.md` by ruling 3.
4. Move this plan to `docs/archive/plans/` with a status line: the commits, the CI runs and the
   rulings. One commit with the entries: `docs: record the Dependabot bumps #34 and #35`.
5. Remove the review's worktree (`wt35` in the session's scratch folder) and the local
   `refs/review/pr34` and `refs/review/pr35`.
6. On the owner's go, push that commit. It changes `docs/` only, so no CI run follows. Deleting the
   two PR branches on origin is its own ask.

## Stop and ask

A head or `origin/main` that has moved other than as Task 2 step 1 allows; a merge GitHub refuses;
a diff that names anything else; a CI run that fails.
