# Dependabot PRs #31, #32 and #33 Plan

> **Status (2026-12-04):** executed in full. #32 and #31 were merged at their reviewed heads with
> the admin bypass (`1d41605`, `f0c5832`); #33 was redone as `50bae7f` and Dependabot closed it
> after the push. The gates passed on Windows (219 tests). CI passed on all three platforms on
> `f0c5832` (run 47272594714) and on `50bae7f` (run 47274435535). The licence table reads 314 and
> 196. Dry run 47275646549 on `50bae7f` passed on all three platforms: the new action made the
> draft, the run checked it against `dist/` and deleted it, and no `dry-run-*` draft or tag is left.
> The session approved the `signing` environment at the owner's word. Two deviations. With the
> `windows-sys` change cargo points `cssparser-macros` back at `syn` 3.0.9, which undoes #31's side
> effect; Task 2 steps 2 and 4 expected it to stay, and the owner ruled to take cargo's lockfile as
> written. The CI run on `1d41605` alone was cancelled by the next push; the run on `f0c5832` covers
> both merges. No walk was asked for: `cookie`'s bump is in `closed-items.md` › *Accepted limits*,
> and the tab drag left unwalked under `windows-sys` 0.101 is in `open-items.md` › *Accepted
> limits*. Alert GHSA-8wcq-xq25-7fhm reads fixed. No item awaits a ruling.

**Goal:** land the three open Dependabot bumps on `main`: `cookie` 0.18.3 (#31) and
`softprops/action-gh-release` 3.0.5 (#32) as Dependabot made them, and `windows-sys` 0.101 (#33)
redone locally.

**Spec:** the owner asked to process all three after a review (2026-12-04), and ruled that #33 is
redone locally, not merged and not skipped, and that #32 gets its dry run now, not at the next
release.

## Findings (measured 2026-12-04 on Windows 11, `main` at `6de9fc5`, rustc 1.99.0)

All three PRs have `6de9fc5` as their base and are green on `checks.yml`'s three legs.

| PR | What it changes | Checked | Consequence here |
|---|---|---|---|
| #31 `cookie` 0.18.2 → 0.18.3 | `Cargo.lock` only: the version and checksum, and `cssparser-macros` 0.7.1 moves from `syn` 3.0.9 to `syn` 2.0.119 | crates.io source; published 2026-11-23 by the crate's owner, not yanked. `cssparser-macros` asks for `syn >=2, <4`, and both `syn` versions are already in the tree | Fixes alert GHSA-8wcq-xq25-7fhm (medium): private-cookie nonces can repeat in a process that forks. `cargo metadata` resolves `cookie` with no features on, and its lock entry depends on `time` and `version_check` only, so the private-cookie code is not compiled in. The `syn` move is a build-time macro's parser |
| #32 `action-gh-release` 3.0.4 → 3.0.5 | One pin in `release.yml`'s `publish` job | Tag `v3.0.5` resolves to the new pin `88b7839`; `compare/master...88b7839` is `behind`; 20 commits since the old pin | The commits rework draft lookup, release updates and asset upload, which `checks.yml` never runs. The step passes `body_path`, so the new handling of generated notes does not apply |
| #33 `windows-sys` 0.61.2 → 0.101.0 | `Cargo.toml`'s requirement, and in `Cargo.lock` two new entries (`windows-sys` 0.101.0, `windows-link` 0.101.0) | crates.io source; published 2026-11-30 by the crate's owner, not yanked; needs Rust 1.85 | See below |

**What is wrong with #33's lockfile.** It also moves seven crates from `windows-sys` 0.61.2 back to
0.59.0: `dirs-sys`, `errno`, `gio-sys`, `rustix`, `rustls-platform-verifier`, `tempfile` and
`winapi-util`. None of them changed version, so nothing asked for it.

**The local redo, rehearsed** in a worktree outside the repo folder: `Cargo.toml`'s requirement
set to `"0.101"`, then `cargo update -w --manifest-path <worktree>/src-tauri/Cargo.toml`. Cargo
reported "Adding windows-link v0.101.0, Adding windows-sys v0.101.0" and nothing else. Against
`main`'s lockfile the result adds those two entries, points the app at `windows-sys 0.101.0`, and
rewrites 13 existing `"windows-link"` references as `"windows-link 0.2.1"`, which a second version
of that crate makes necessary. Against #33's lockfile it differs in exactly the seven references
above, which stay on 0.61.2.

The release skill's recipe, `cargo update -p <crate> --precise <version>`, does not fit here: the
tree has four `windows-sys` versions, and the 0.61.2 entry serves 26 other crates that must stay on
it.

**What 0.101 changes for the app.** Only `hwnd_at` (`src-tauri/src/main.rs`) uses the crate:
`POINT`, `WindowFromPoint`, `GetAncestor` and `GA_ROOT`. Compared in the registry sources of
0.61.2 and 0.101.0: the two functions have the same library (`user32.dll`), ABI, parameter and
return types; `HWND` is `*mut c_void` in both; `POINT` is the same two `i32` fields under
`repr(C)`; `GA_ROOT` is 2 in both. `windows-link`'s `link!` macro gives the same `#[link]`
attribute on x86_64 (the Windows release target) and now writes `unsafe extern`, so the calls stay
`unsafe`. #33's own CI run compiled the app against 0.101 on Windows and passed clippy and the
tests.

**The licence table.** By the "Regenerating" walk in `src-tauri/THIRD-PARTY-LICENSES.md`, `main`
gives 312 crates and 194 in the `MIT OR Apache-2.0` row, matching the file. The redo gives 314 and
196; no other row moves.

**The merges need the admin bypass.** All three PRs read `BLOCKED`, `REVIEW_REQUIRED`: the
ruleset on `main` asks for one approving review, and the owner's account bypasses it, as it did
for the earlier Dependabot PRs. Reviewed heads: #31 `511fd80d372847241e79fb93e5a0b77beec93263`,
#32 `279c0e91ad92ef56796e0b6638e4df454f46da72`, #33 `c5694c0c82608446ea8ae4c1763038420571a289`.

**A closed item's trigger fires.** `docs/closed-items.md`, "#46: an action bump on the publish
path first runs on a real tag", says to reopen when a Dependabot bump touches
`softprops/action-gh-release`. #32 does. What it asks for is a dry run of the Release workflow
before that action meets a real tag.

No reopen trigger in `docs/open-items.md` fires, and no other file states the `windows-sys`
version, the crate counts or the action's version.

Not measured: the app running in a window on any of the three bumps; the Release workflow with
the new `action-gh-release`; whether GitHub rebases #31 cleanly once #32 has merged (they touch
different files); the redo's lockfile on macOS and Linux, which CI first checks after the push.

## Owner decisions this plan waits on

1. The go to execute this plan. It covers Tasks 0, 2 and 3 and the local commits they make, and
   nothing that reaches GitHub. Task 2 waits for Task 1, so without the merge go below only
   Task 0 runs.
2. The go to merge #31 and #32, which names the admin bypass. Recommended: merge both.
3. Whether #31 needs a walk. Recommended: none. The fixed code is not compiled into the app.
4. Whether #33's redo needs a walk on the Windows VM (a tab dragged onto another window, which is
   what `hwnd_at` serves). Recommended: none. The four declarations the app uses are unchanged.
5. Each push, the dispatch of the dry run, and each ruling at triage.

## Global constraints

- No dependency change beyond the three PRs'. Never a bare `cargo update`.
- Gates, from the repo root, before the commit in Task 2:
  `cargo fmt --manifest-path src-tauri/Cargo.toml --check`,
  `cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets --locked -- -D warnings`,
  `cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked`.
  No frontend file changes, so `node --check` is left to CI.
- Straight onto `main`, committed locally. No AI attribution.
- Nothing runs the app on the host PC. The gates run on the Windows host only.
- A PR is merged only at the head that was reviewed. A head that has moved is read again
  (`gh pr diff`, and the checks in the release skill) before anything else.

## Task 0: commit this plan

On the go to execute: as `docs: plan the Dependabot bumps from #31 to #33`, on local `main`.

## Task 1: merge #32, then #31

On the owner's go for the merges, the admin bypass named.

1. `git fetch`. `origin/main` is still `6de9fc5`, `gh pr view 32 --json headRefOid` still gives
   the reviewed head, and `compare/master...88b783939ccdbabad21b9a37510aed7fad5f2e60` on the
   action's repo still says `identical` or `behind`. Otherwise stop.
2. `gh pr merge 32 --rebase --admin --match-head-commit 279c0e91ad92ef56796e0b6638e4df454f46da72`.
   `git fetch`; `git diff 279c0e9 origin/main` prints nothing.
3. `gh pr view 31 --json headRefOid` still gives the reviewed head. Then
   `gh pr merge 31 --rebase --admin --match-head-commit 511fd80d372847241e79fb93e5a0b77beec93263`.
   `git fetch`; `git diff 6de9fc5 origin/main --stat` names two files only: `release.yml`, one
   line changed, and `src-tauri/Cargo.lock`, three lines changed (`cookie`'s `version`, its
   `checksum`, and the `syn` reference under `cssparser-macros`).
4. If GitHub refuses #31 as out of date: comment `@dependabot rebase` on it, wait for its checks,
   read its new diff, and merge at the new head.
5. The `checks.yml` run on `main` passes after each merge.
6. Local `main` carries this plan's commit, so it is rebased onto `origin/main`
   (`git rebase origin/main`), not pulled.

## Task 2: redo #33

1. Make a worktree of local `main` as Task 1 left it (its history holds both merged commits)
   in the session's scratch folder, which is outside the repo:
   `git worktree add --detach <scratch>/redo33 main`. Detached, so no branch is made. In it,
   change the requirement in `src-tauri/Cargo.toml` from `"0.61"` to `"0.101"` and run
   `cargo update -w --manifest-path <scratch>/redo33/src-tauri/Cargo.toml`. Expect the two
   "Adding" lines and no other.
2. Compare the worktree's lockfile with `main`'s, entry by entry. Expect what the rehearsal gave:
   two entries added, the app's reference moved, 13 `windows-link` references renamed, and no
   entry on `windows-sys` 0.59.0 that was not on it before. Anything else: stop and ask.
3. Copy `Cargo.toml` and `Cargo.lock` into the checkout together.
4. Account for every line that differs from #33's lockfile (`git fetch origin pull/33/head`):
   the seven references, plus what #31 changed if Dependabot has not rebased #33 by then:
   `cookie`'s version and checksum, and `cssparser-macros`'s `syn` reference.
5. Rerun the "Regenerating" walk of `src-tauri/THIRD-PARTY-LICENSES.md` with a throwaway script
   over `cargo metadata`'s output, counting every row by the file's own order of rules. Expect
   314 crates and 196 in the first row, and every other row equal to the table's. Set the two
   numbers.
6. Gates. Expect all to pass.
7. Commit the three files as `chore: bump windows-sys to 0.101, from #33`, with a body saying
   that only the app's own dependency moves and that the licence table counts the two new crates.

## Task 3: review and triage

1. Change review loop on Task 2's commit and on what the two merges put on `main`, until a pass
   finds nothing.
2. If the owner asked for a walk: stop here, before Task 4, and write its brief as a change to
   this plan, which reopens the plan review. None is planned.
3. Triage with the owner, one item at a time. Each is the owner's ruling; the recommendation is
   to accept each as a closed item under `docs/closed-items.md` › *Accepted limits*, as the
   `libc` bump was:
   - `cookie` 0.18.3 landed without a walk: the changed code is not compiled in; CI compiled and
     tested #31's lockfile on all three platforms.
   - `windows-sys` 0.101 landed without a walk: the four declarations the app uses are unchanged
     and the gates passed on Windows.
   - Anything the review loop skipped.

   The entries for what the owner accepts are written in Task 5, and add what CI and the dry run
   showed by then.

## Task 4: push, then the dry run for #32

The dry run goes after the redo is on `origin/main`, so that one run rehearses the new action
and packages both crate bumps on all three platforms.

1. On the owner's go, push `main`: this plan's commit and Task 2's. The `checks.yml` run on
   `main` passes on all three legs, which is the redo's lockfile's first check on macOS and
   Linux. A failure: stop and report.
2. On the owner's go: `git fetch`, and `origin/main` is still the commit step 1 pushed. Then
   `gh workflow run release.yml --ref main`. The owner approves the `signing` environment on
   the run's page.
3. Pass: the run ends green, which includes its own check of the draft's assets against `dist/`
   and its deleting the draft; `gh release list` shows no `dry-run-*`. This is the dry run that
   closed item #46's trigger asks for.
4. If it fails in the publish steps: stop and report. Reverting #32's commit is the way back, on
   the owner's go. A failure in a build leg is read against the two crate bumps first. A
   `dry-run-*` draft the run left behind is reported too; deleting it is the owner's go.

## Task 5: close out

1. Move this plan to `docs/archive/plans/` with a status line giving the commits, the gates and
   the dry run's id and result, add the triage entries, and add a dated line under closed item
   #46 naming that dry run as the one its trigger called for. One commit,
   `docs: record the Dependabot bumps from #31 to #33`.
2. Remove the worktrees in the session's scratch folder (`git worktree remove`: the review's
   `wt33` and Task 2's `redo33`) and the local `refs/review/pr31`, `pr32` and `pr33` refs. The
   review made them; they are not branches.
3. On the owner's go, push that commit. Dependabot closes #33 by itself once `main` has 0.101;
   if it has not within a day, ask the owner before closing it by hand. The merged PRs' branches
   stay on origin; deleting each is its own ask.

## Execution

The main session runs every task: the edits are one line in `Cargo.toml`, two in
`THIRD-PARTY-LICENSES.md` and a generated lockfile. Serial. Stop and ask on: a PR head or
`origin/main` that has moved; a merge GitHub refuses for any reason other than being out of
date; a lockfile difference the rehearsal did not show; any gate or CI run failing; a licence
count other than 314 and 196.
