# Sending a walk to another machine

A session on the owner's PC does not run every walk itself. Linux and macOS
checks need a real WebKitGTK or WKWebView, and on Windows the app is driven on
the VM (`SKILL.md`, *1. Before launching*). The walk goes to the Claude Code
session on that machine, which follows `SKILL.md`, `linux.md` or `macos.md`
there and reports back.

Those sessions show in `ListAgents` under names the owner gives them
(`md-viewer-win` and `md-viewer-lin`, seen 2026-12-16) and answer by
`SendMessage`.

## The brief

The session there knows only what the brief says, so make it self-contained:

- what to check, and what counts as a pass;
- the exact commands;
- the guard rails: settings as that platform's file says (isolated, or backed
  up and restored), kill only its own PIDs, ask before any change to the OS;
- where a worktree goes, if it needs one: under `.claude/worktrees/`. The
  owner's worktree hook denies `git worktree add` anywhere but there and
  `<temp>/claude/` (read on the PC 2026-12-22; not checked on the others);
- "report only: no edits, commits or pushes";
- "decisions go to the owner through me".

Relay every decision a report raises to the owner (`CLAUDE.md` →
*Decisions*).

## Unpushed work

The session there sees only what is on GitHub. To walk commits that are not
pushed yet, push them to a temp branch named `walk/<topic>` and send the
branch name and the tip hash. Never send the change itself as a patch or as
pasted code: a long message can arrive cut off (seen 2026-10-15).

Pushing a `walk/*` branch, and deleting it once the walks are done, need no
ask (`CLAUDE.md` step 7).

## Open items that wait for a walk

Before writing the brief, look in `docs/open-items.md` for entries whose
reopen trigger is a walk on that platform, or that ask the next walk there to
record something. The wording varies ("Next Linux walks log…", "Reopen on the
first walk that…"), so search for `walk` and read each hit's entry. Add their
checks to the brief as report-only, and tell the owner which were added: they
go beyond the walk's own purpose.
