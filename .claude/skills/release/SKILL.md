---
name: release
description: Cut a release of T4 Markdown Viewer — bump the version, tag it, and let CI build and publish for all three platforms. Use when asked to release, ship, cut a version, or bump the version (major/minor/patch).
---

# Releasing

Pushing a `v*` tag is the whole trigger. `.github/workflows/release.yml` then
builds Windows, macOS and Linux packages, signs them, writes the updater
manifest and publishes a GitHub release. **A published release is public and
installed copies will offer it as an update**, so get the version right before
the tag goes up.

## The version lives in two files

| File | Form |
| --- | --- |
| `src-tauri/Cargo.toml` | `version = "1.2.0"` (line 3) |
| `src-tauri/Cargo.lock` | under `name = "t4-markdown-viewer"` |

Edit the first; refresh the lock with `cargo check --manifest-path
src-tauri/Cargo.toml` rather than hand-editing it. `tauri.conf.json` has no
`version` key — Tauri falls back to the crate's, so the installer is named from
`Cargo.toml`.

The `version` job in the workflow compares the tag against `Cargo.toml`. It
exists because the failure it catches is silent otherwise: a release called
v1.3.0 shipping an installer named 1.2.0, which the updater then refuses.

## Steps

1. **Land the work first.** Feature commits are separate from the release
   commit. Check `git status` is otherwise clean. Checks nothing else
   makes:
   - **Dependabot pull requests** (`gh pr list --author app/dependabot`).
     Before merging one, note its head commit (`gh pr view <n> --json
     headRefOid`) and read its diff (`gh pr diff <n>`). Every changed line
     should be a version, pin or checksum, and nothing should change outside
     those. Then check where each new version comes from:
     - **An action's new pin** is a commit on the action's upstream default
       branch. `identical` or `behind` passes; `diverged` or a 404 does not:

       ```sh
       gh api repos/<owner>/<action>/compare/<default-branch>...<new-sha> --jq .status
       gh api repos/<owner>/<action>/compare/<old-sha>...<new-sha> --jq '.files[].filename, .commits[].commit.message'
       ```

     - **A Cargo.lock entry** names
       `registry+https://github.com/rust-lang/crates.io-index` as its
       `source`.

     Merge only once `gh pr checks <n>` shows every check passed: the branch
     ruleset requires none (read 2026-12-23), so the merge goes through
     whatever they say. Merge with
     `gh pr merge <n> --rebase --admin --match-head-commit <sha>`.
     `--rebase` keeps Dependabot's `ci:` or `chore:` subject
     (`.github/dependabot.yml`), so the bump stays off the release page.
     `--admin` is needed because that ruleset asks for an approving review
     and nobody else reviews here. `--match-head-commit` refuses the
     merge if the PR's head is no longer the commit whose diff was read. When
     two PRs touch the same file, merging the first can make Dependabot rebase
     the second and change its diff: note its new head and read the diff again.
     A bump that needs changes of its own is redone locally
     instead, as a `chore:` or `ci:` commit naming the PR. For a Cargo bump
     redone locally, edit `src-tauri/Cargo.toml` and run
     `cargo update -p <crate> --precise <version>` in `src-tauri` of a
     worktree outside the repo folder, under `<temp>/claude/` (the one such
     place the owner's worktree hook allows; read on the PC 2026-12-24), then
     copy `Cargo.toml` and `Cargo.lock` into the checkout together: an
     editor's Rust tooling resolves a changed `Cargo.toml` by itself within
     seconds, and its lockfile, though valid, can differ from the one that
     was reviewed. When
     the lockfile holds more than one version of the crate, `-p <crate>`
     does not say which one to move: change the requirement and run `cargo
     update -w` instead, which adds what the new requirement needs and keeps
     the versions already locked, though it may re-point a dependency from
     one locked version to another (cargo 1.99.0, Windows, 2026-12-04). Then
     check that `git hash-object src-tauri/Cargo.lock` prints the id of the
     PR's own lockfile (`git fetch origin pull/<n>/head`, then
     `git rev-parse FETCH_HEAD:src-tauri/Cargo.lock`), or account for every
     line that differs. A PR that changes the shipped runtime (any Cargo
     crate) also gets the owner's ruling on whether it needs a walk before
     it ships. A change that adds or drops a crate (a `name =` line added to
     or gone from `Cargo.lock`), merged or redone locally, recounts the Rust
     table in `src-tauri/THIRD-PARTY-LICENSES.md` as its "Regenerating"
     section says: nothing else compares that table with the lockfile.
   - **highlight.js and mermaid.** `src/vendor/highlight.min.js` and
     `src/vendor/mermaid.min.js` are vendored, so Dependabot never offers a
     new release. Check for one; a bump swaps the file and its version line in
     `src-tauri/THIRD-PARTY-LICENSES.md`. mermaid stays on 11.x until 12.x is
     checked against the macOS 13 WebView. And a mermaid bump re-measures
     which diagram types put foreignObjects in their drawings (see
     `warmSources`).
   - **Libron.** `src/fonts/libron/` holds the WOFF2 build (`Libron_Web.zip`)
     of [nicoverbruggen/libron](https://github.com/nicoverbruggen/libron),
     vendored too. Check for a newer release; a bump swaps the four `.woff2`
     files and `OFL.txt` together, unmodified (the OFL reserves the name
     Libron), and the version in `src-tauri/THIRD-PARTY-LICENSES.md` and in
     the `@font-face` comment in `src/base.css`.
   - **Actions on the publish path.** If an action in the `publish` job
     (`softprops/action-gh-release`, `download-artifact`) was bumped since the
     last tag (`git diff <last tag> -- .github/workflows/release.yml`), run a
     dry run (below) first. Dependabot's pull requests run only `checks.yml`,
     so the dry run is the only place those run before a tag.
   - **tauri-cli and the signing steps.** After a tauri-cli bump, or any
     change to the signing steps, run a dry run (below) before the tag. The
     reasons are under *Signing*.
2. **Verify** — `cargo test --manifest-path src-tauri/Cargo.toml`. CI runs the
   same suite on all three platforms, so a failure here is a failure there. The
   release build does not run the tests itself; the Release workflow runs the
   same checks separately, at the tagged commit.
3. **Get the version from the owner.** Never choose it. Ask it as its own
   question, with a recommendation and its reasons, and bump only once the
   owner names the number; a go to release, or a "probably x.y.z?" left
   unanswered, is not a version. Recommend by this project's pattern, not by
   textbook semver or by how much work went in:
   - **Minor** only for something the app could not do before: a new
     platform, a new file type, a new panel, a new tool such as find or
     zoom.
   - **Patch** for everything else: a fix, or a follow-up or change to what
     the app already does, however large (centring the reading column was a
     patch).

   When the owner has already named the kind (patch, minor or major), that
   names the number, the next one of that kind after the version in
   `src-tauri/Cargo.toml`: state it in one line and go on, without asking.

   A published version cannot be taken back: withdrawing it does not undo
   the copies that took it, and they cannot step down to a lower version.
4. **Bump** `Cargo.toml`, then `cargo check` to refresh `Cargo.lock`. Plain
   `x.y.z` only — the rpm tooling rejects a `-rc.1` suffix, and the workflow
   refuses such a tag, but only once the tag is already public. Catch it here.
5. **Commit the bump on its own**, touching only those two files:

   ```
   Release 1.3.0

   <one line per topic this release gives the reader, as `CLAUDE.md` →
   *Commit messages* says: at most 72 characters each, a blank line between
   topics, no bullets. This is for `git log` only — the release page is
   built from the feature commits' subject lines, not from here.>
   ```

6. **Tag and push.** Ask three numbered questions in one turn: the release
   title (see *Release notes*), the go for the tag and the two pushes, and the
   signing approval by CLI (see *Signing*). Then, on a yes to the first two:

   ```sh
   git tag v1.3.0
   git push origin main
   git push origin v1.3.0
   ```

   Push the branch before the tag, or CI builds a commit GitHub does not have.
   The release does not depend on that run: it runs the same checks itself, at
   the tagged commit, and publishes nothing unless they pass.

   The push to main prints `remote: - Changes must be made through a pull
   request.` and still lands. The branch ruleset requires pull requests, and
   the owner, as admin, bypasses it by design (ruleset read 2026-12-23). Read
   the ref line (`<old>..<new>  main -> main`, no leading `!`), or check that
   `git rev-list --left-right --count origin/main...main` prints two zeros,
   and don't report the notice as a problem.
7. **Approve the build.** The run waits at the three build legs until the
   `signing` environment is approved: by CLI if the owner said yes at step 6,
   otherwise by the owner (see *Signing*). Once the release is published, check
   its title (see *Release notes*).
8. **Tick first runs.** If `docs/open-items.md` has a *First runs* section, or
   an entry that reopens at a push to `main` or at a Release run, tick every
   sub-item this release (or the push before it) proved, with the run id,
   and move the item to `closed-items.md` once all are ticked. Commit as `docs:`.

## Checking the packaging without burning a version

`workflow_dispatch` on the Release workflow builds every artifact, then
rehearses the publish job: it writes `latest.json` and the notes, uploads
everything to a **draft** release tagged `dry-run-<run id>` (named "Dry run —
…"), checks the draft's assets match `dist/`, and deletes it. A draft never
creates its tag, so nothing public changes. The `checks` job is skipped. Use
it when the doubt is about packaging or the publish path rather than code.

A `dry-run-*` draft left on the Releases page means a run never got to clean
up. It is safe to delete by hand (`gh release delete dry-run-<id> --yes`).

## Release notes

The publish job builds them from `git log` since the previous tag. Every commit
subject in the range becomes a bullet, and the newest one becomes the release
title after the tag — `v1.3.0 — View SVGs and images in a tab`. Dropped from
both: the `Release x.y.z` commit itself, and anything prefixed `ci:`, `docs:`,
`release:` or `chore:`.

So the subject line of each feature commit *is* the release note. Write it for
the person reading the release page. The commit body is for whoever runs `git
log` — it does not reach the page.

The title should name the release's most significant change, and the newest
subject is often a minor fix. Before tagging, list the subjects the range
will give, show the owner the title in full (`vX.Y.Z — <subject>`, with the
most significant subject) and get their yes to it. Rank by data loss or hangs
prevented first, then new capability, then polish; a change whose own subject
calls it invisible is never the title. After the publish, if the title is
another subject, retitle to the one agreed; that yes covers the edit:
`gh release edit vX.Y.Z --title "vX.Y.Z — <subject>"`. That keeps the
`tag — subject` form and leaves the notes, the tag and the assets alone. A
range with no unprefixed subject gets the bare tag as its title: agree a
plain description with the owner instead, such as
`vX.Y.Z — Dependency updates`.

Install instructions are not on the release page. They are in the README, which
is one place to correct rather than one per release.

The updater's `latest.json` is written by the publish job, which is the only one
holding all three platforms' signatures at once. It cannot carry the real notes
(it runs before the release exists), so it links to the tag.

## Signing

Every signing secret lives in the `signing` **environment**, not in repo
secrets. Only main and `v*` tags may use it, and every leg does, so a dispatch
from any other branch fails every leg. The environment also requires the
owner's approval, so a push to main alone cannot sign anything: every Release
run, tag or dispatch, waits at the build legs until the owner approves it
(Actions → the run → *Review deployments* → `signing` → *Approve and deploy*;
one approval releases all three legs). By CLI:
`gh api -X POST repos/toperux/t4-markdown-viewer/actions/runs/<run id>/pending_deployments -F 'environment_ids[]=22673426996' -f state=approved -f comment=ok`.
An unapproved run waits up to 30 days, then fails. The build is split so the secrets never
meet the compile: *Build the app* (`cargo tauri build --no-bundle`) runs every
build script and proc-macro with no secrets in env; *Bundle and sign* (`cargo
tauri bundle`) compiles nothing and holds the keys.

Ask for the approval in the same turn as the go for the tag push or the
dispatch, as its own numbered question ("1. Dispatch the dry run? 2. Approve
signing for you by CLI once it waits?"), so the run does not sit on a click
in the GitHub UI or on a later question. Approve only on a yes to that
question: a go on the tag or the dispatch is not one. Check
first that the one pending deployment is `signing` and that
`current_user_can_approve` is true:
`gh api repos/toperux/t4-markdown-viewer/actions/runs/<run id>/pending_deployments`.

`TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` sign the
updater `.sig` files. Without them *Bundle and sign* errors rather than
shipping a release no installed copy can accept. If it fails there, suspect
the secrets first.

`APPLE_CERTIFICATE` and `APPLE_CERTIFICATE_PASSWORD` hold the self-signed macOS
certificate shared with t4-git-ui and kept outside both repos. The workflow
imports it itself, after the compile, because Tauri's own import only accepts
Apple-named certificates. A missing or wrong one fails *Import the macOS
signing certificate*. Set them before pushing a tag. Before the first tag after
any change to the signing steps, run a `workflow_dispatch` packaging build and
check the macOS leg passes: once a tag is public the only fix is re-running
the job, never retagging, and re-running cannot fix a workflow bug. Rotating
the certificate means updating the fingerprint in *Check the macOS signature*,
which checks the bundle, the `.app.tar.gz` and the `.dmg`. An ad-hoc identity
(`"signingIdentity": "-"`) is no substitute for the certificate: it differs
on every build, so macOS would ask for the folder grants again after each
update.

`CERTUM_EMAIL` and `CERTUM_OTP` sign the Windows exe and installer with the
Certum Open Source certificate in SimplySign's cloud, through `ssign`. Only the
Windows leg's *Bundle and sign* is handed them. `CERTUM_OTP` is the TOTP seed
from the SimplySign activation QR, and can sign as the project until it is
regenerated. A missing or wrong one fails *Bundle and sign* on Windows; a
build signed with anything else fails *Check the Windows signature*. The
certificate expires **2027-09-22**. Renewing it means updating the thumbprint
in that check, and a new QR means updating `CERTUM_OTP`.

**After any tauri-cli bump, run a dry run before the next tag.** *Pin the
AppImage tools* seeds the bundler's tool cache with hashed copies under the
file names tauri-bundler 2.10.1 (tauri-cli 2.12.1) uses: AppRun, linuxdeploy
`07333c6`, the appimage plugin and the runtime. The gtk and gstreamer plugin
scripts ride inside the bundler, pinned by the CLI's own checksum. A bundler
that renames or adds a tool downloads it again, and *Bundle and sign* fails on
the Linux leg when its log shows a download. Update the names, URLs and hashes
there, and the version in *Install the Tauri CLI*.

**When *Check the AppImage has no libwayland-client* fails.** Library found:
a CLI or linuxdeploy change bundled the runner's `libwayland-client` again, and
that AppImage opens no window on a recent Mesa (1.7.2 on Ubuntu 26.04). Find
which change did it and don't ship; t4-git-ui's `ee39631` repacked the image
without it, if a way back is needed. AppDir missing: the bundler stopped
leaving it beside the image. Change the check to list the built image instead;
don't drop it.

## Gotchas

- **Icon changes need `touch src-tauri/build.rs`.** `tauri-build` does not
  declare the icon files as build inputs, so a rebuild silently keeps the old
  icon embedded in the exe. Verify with `[System.Drawing.Icon]::ExtractAssociatedIcon`.
- **Only Windows has a trusted signature.** SmartScreen can still warn until
  the Certum certificate builds reputation. macOS is self-signed and not
  notarized, so it has a quarantine flag. Both are documented in the README.
- **`.deb`/`.rpm` installs do not self-update** — `update.rs` reports them as
  not installable and sends the user to the download page instead.
- The macOS updater takes the `.app.tar.gz`, not the `.dmg`. Humans take the
  `.dmg`. Both are published.
