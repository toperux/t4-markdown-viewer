---
name: squash-commits
description: Squash the unpushed commits on main into logical ones before a push or PR (`CLAUDE.md` step 7, "Package"). Use when asked to squash, package, regroup or fold commits, or to get main ready to push.
---

# Squashing commits for a push

`CLAUDE.md` step 7 sets the rules: when packaging happens, the rehearsal in a
throwaway worktree, and the ask before a push. This skill holds the how-to.

## What "related" means

"Squash related commits" means related to the feature a commit improves, not
related to each other. Ask of each unpushed commit: does it add something the
app could not do at all, or improve something it already did?

- **Something new** stands as its own commit.
- **An improvement to a feature that is still unpushed** folds into that
  feature's commit.
- **An improvement to a feature already pushed**, released or not, is a fix.
  It keeps its own commit, with a modest subject.

Every subject without a prefix becomes a line on the release page (`CLAUDE.md`
→ *Commit messages*), so a follow-up left standing as a feature overstates
what the release adds.

## The rehearsal

Make the throwaway worktree under `.claude/worktrees/` or `<temp>/claude/`:
the owner's worktree hook denies `git worktree add` anywhere else (read on
the PC 2026-12-22).

1. Run the rebase in the throwaway worktree as
   `git -c rerere.enabled=false rebase …`. Where rerere is on, the rebase
   still stops at a conflict, but the file already holds the resolution an
   earlier rebase recorded, with no markers and one output line to say so
   (git 2.55.0, Windows, 2026-12-24).
2. Compare the result with the branch: `git diff --quiet <new tip> <old HEAD>`
   exits 0 when the trees are identical.
3. Run the gates in the worktree: the three cargo commands in
   `.claude/rules/rust.md`, and `node --check` on `src/app.js` and
   `src/diagram-frame.js`.
4. Keep a `backup/pre-squash-<date>` branch at the old HEAD. Check that
   `main` is checked out and still at that HEAD, with no uncommitted change
   to a tracked file, and only then `git reset --hard` main onto the tested
   tip.

The identical-tree check covers the tip only. Each rehearsed commit before
it is a tree that never existed before, and a test run there executes it, so
keep a test in or after the commit that adds the isolation it relies on (the
`cfg(test)` `config::dir()` redirect, for one). Folded in ahead of it, the
test writes the real app-data folder.

When a fold conflicts:

- Aim a fixup at the commit its code builds on, which is not always the
  feature it is about.
- Put docs that record a later event, such as a run on another platform, in a
  standalone `docs:` commit.
- A commit meant to fold into an earlier logical commit may have to fold into
  the next one instead. Report where it went.
