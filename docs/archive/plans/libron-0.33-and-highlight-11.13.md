# Libron v0.33 and highlight.js 11.13.0 Plan

> **Status (2026-12-17):** Libron is `4ea0d63`, highlight.js `be87390`; the five files match the
> table below. Gates on Windows clean, 219 tests passed for each. The change review had no findings.
> CI passed on all three platforms on `walk/1.9.7` (run 49800945735). Ruled B and walked at
> `be87390` on Windows 11 26H2 build 26300 (WebView2 159) and Ubuntu 26.04.1 under Xvfb (WebKitGTK
> 2.52.6), not on the Mac: S1 to S4 passed on both and W1 on Windows. One thing in the brief was
> wrong: it expected PowerShell to be coloured, and neither version has that language. Triaged
> 2026-12-17: three limits accepted with a trigger and one item deferred (`open-items.md`), one
> limit accepted with none (`closed-items.md`), and the tab drag closed. Not pushed to `main` when
> this was written.

**Goal:** update the two vendored files Dependabot does not watch, and ship both in 1.9.7: Libron,
the built-in document font, v0.32 to v0.33, and highlight.js, which colours code, 11.12.0 to
11.13.0.

**Spec:** the owner's ruling of 2026-12-16: update both first and include them in 1.9.7. The release
skill's rule: a bump swaps the files unmodified, and their version lines.

## Findings (2026-12-16, Windows 11, `main` at `8d9682e`)

### Where the files come from

- The files in the repo are byte for byte the old releases', so nothing local is lost.
- highlight.js 11.13.0 was published 2026-12-15. `highlight.min.js` is the same file on the
  project's `cdn-release` repo, cdnjs and unpkg: 137,589 bytes.
- Libron v0.33 was published 2026-12-05. `Libron_Web.zip` has the SHA-256 GitHub records for it.
  The project's `LICENSE` is byte for byte our `OFL.txt`.

| File | SHA-256 |
|---|---|
| `highlight.min.js` | `06304a5de1d3fa5b5d4029e6036b083d061e9f023f27e1ee9cc03a504fa92aba` |
| `Libron-Regular.woff2` | `af29eda999b4549b2e7dd83e2631cf77e52843c2b75dc0c7d58b87941a1d8bbd` |
| `Libron-Bold.woff2` | `f0ec83b59a55b5e7adcac0d87dd1aba84a7cca115da2d8c2e2a01406f86807d8` |
| `Libron-Italic.woff2` | `29fa4a4c3a0c0460b7d45ffe1873bc8f4f3664beede78c94b3f2fd19ce2f702b` |
| `Libron-BoldItalic.woff2` | `014350f6b9581b959c2548c2a13e906d3da25b0ce185f04a09f88319d04b2ff9` |

mermaid stays: 11.17.2 is the newest 11.x.

### highlight.js: what changes

Old and new were run side by side in Node on 5,475 code samples (18 MB): files from this repo and
the local crate sources, and the code blocks in their Markdown.

- The same 36 languages and aliases, and the same functions.
- The text of a sample is never altered, and no sample fails.
- No colour class appears that the old version did not also use on these samples.
- 719 samples are coloured differently. Shell code changes most: 215 of 284 `bash` samples.
- Total time fell from 2.8 s to 2.2 s.

That run compares highlight.js's own output. `app.js` then splits a shell block into lines
(`splitLines`) and keeps a hyphen with its neighbours (`holdHyphens`), so its own code was run too,
in headless Edge with the default theme (`azure-devops-dark`), on 493 shell blocks. The page takes the functions from
`app.js` by script, unedited. The blocks: 226 `bash`, 159 `console`, 76 `sh`, 12 `powershell`, 12
`shell`, 7 `bat` and 1 `cmd`. (Neither version has a grammar for `powershell`, `bat`, `cmd` or `fish`: they
stay plain, and `app.js` still splits them into lines.)

- The text and the number of lines are right in all 493, with both versions.
- **Fewer commands break after a hyphen** (Chromium only). Of 5,813 hyphens, 140 had the next
  character on another line before, and 40 do now, at each of 260, 340 and 480 px of content width;
  at 700 px, 25 before and 2 now. "Another line" is a difference of over 4 px between the tops of
  the two characters. The old version coloured `help` in `--help` by itself, which let the line break
  inside it.
- Two of the 40 are new: `--[a-z-]+` in one script's pattern, and `--=x`, made up for this test. The
  other 38 come right before a `$` variable, as in `name-$VERSION`, and broke before too.
- Elements go from 19,437 to 21,153, and colouring and splitting all 493 from 49 to 56 ms.

What a reader sees:

1. **Options in shell commands get a colour** (`--release`, `-p`); they were plain.
2. `TODO:` in a shell comment gets its own colour.
3. In Python and Swift, calls and properties get a colour.
4. In C, C++ names such as `string` and `vector` no longer do.

**Slow code.** Made-up input: 38,317 random repeated shapes of 12 KB in all 36 languages: 60 took over 250 ms
before and 29 do now; none got slower. The clearest fix is C#: `async ` repeated to 100 KB took
18.2 s before and 0.02 s now. Still slow, as before: 100 KB of one unbroken word marked as Java, 19 s.

**If the script did not run** in some webview, code would show without colours: `highlight()` in
`app.js` catches the error. It has no `eval`, and no lookbehind in its patterns, as before.

### Contrast of the new colours

Each is a colour the theme already uses for other code. Measured against the code background in all
15 themes; 4.5 is the usual target for text:

| Colour | Used for | Under 4.5 |
|---|---|---|
| `.hljs-attr` | options in shell commands | light Azure DevOps and its blue variant 4.4, Solarized dark 3.5, Solarized light 3.0 |
| `.hljs-property` | properties in Python | the same four, the same values |
| `.hljs-title` | calls in Python and Swift | Solarized dark 3.5, Solarized light 3.0 |
| `.hljs-doctag` | `TODO:` in a shell comment | the light Azure DevOps two 3.6, the light GitHub two 4.3 and 4.1, Solarized dark 2.8, Solarized light 3.8 |

Solarized's plain code text reads 4.1 and 3.6 here, so its palette is low throughout. Options were
plain code text before, with more contrast. They are upright and of regular weight, so their width
does not change.

### Libron: what changes

Measured in headless Edge at 100 px, all four styles: line height and the height of `x` are the same,
so the open item on the document font's size (`docs/open-items.md`) does not reopen.
Of the characters measured (letters, digits, common punctuation, umlauts), only the en dash is
wider, by 6% to 21%. The arrows `← → ↑ ↓ ↩` now come from Libron; another font drew them before.

Six documents from this repo, 1,100 px wide: none of the 610 paragraphs and list items changed
height, nor did the pages.

### Not measured

- The app's own window, on any platform. The look was checked in headless Edge with `base.css`, the
  themes and `app.js`'s own `highlight()`.
- WebKit (macOS, Linux), for either file.
- A very long command block (an accepted limit in `docs/open-items.md`), which has a few more elements
  now: 9% over the 493 blocks.
- The Rust tests pass, but none of them runs highlight.js or the font.

## Ruling

**Is this walked in the running app before 1.9.7 is tagged?** **Ruled B by the owner, 2026-12-16.**

- **A. No walk.** Quicker. highlight.js has a rewritten engine and is one day old, and WebKit has not
  run it. If it failed there, code would lose its colours on macOS or Linux in a published release.
- **B. A short walk first (Task 4)** on the Windows VM and on the Mac or the Linux VM. It needs the
  owner to open those viewer sessions, and a go to push a temporary `walk/1.9.7` branch. On Windows
  it also drags a tab between two windows, which closes an open item.

Recommended: B.

## Chosen without asking

- Two commits, one per file set, so that either can be reverted alone.
- Libron's has the `chore:` prefix, as its last two bumps did; those changed letter shapes, which
  readers see as much as a dash. highlight.js's has none, because the new colours are plain to see.
  Its summary line leaves the slow C# case out: that was measured on made-up input only.
- No theme colour is changed here; that would be a change of its own.

## Task 1: Libron

On the owner's go. On `main`, in the working tree.

1. Copy the four WOFF2 files from v0.33's `Libron_Web.zip` over `src/fonts/libron/`. `OFL.txt` stays:
   v0.33's `LICENSE` has its SHA-256, `bc596e272be47691f70c090bca17a8b6e58bd021baada8be18510beceed6cfbd`.
2. `v0.32` becomes `v0.33` in the `@font-face` comment of `src/base.css` and in
   `src-tauri/THIRD-PARTY-LICENSES.md`.
3. Commit: `chore: bump Libron to v0.33`, with a body of one or two lines: the wider en dash, the
   arrows, and that `OFL.txt` is unchanged.

## Task 2: highlight.js

1. Copy 11.13.0's `highlight.min.js` over `src/vendor/highlight.min.js`.
2. `v11.12.0` becomes `v11.13.0` in `src-tauri/THIRD-PARTY-LICENSES.md`.
3. Commit: `Colour options in shell commands, and calls in Python and Swift`, with a body of one or
   two lines: highlight.js 11.13.0, and that it no longer stalls on some C# input.

Checks for both, before each commit:

- The SHA-256 of each staged file (`git show :<path> | sha256sum`) matches the table above.
- `git diff --cached --stat` names only that task's files.
- `cargo fmt --check`, `cargo clippy … -- -D warnings` and `cargo test --workspace --locked` pass.
  Rehearsed in a worktree with both updates: format clean, 219 tests passed.

## Task 3: change review

A reader who did not make the change reviews both commits, in a loop, until a pass finds nothing.

## Task 4: the walk (ruling B)

1. On the owner's go, `git push origin main:walk/1.9.7`. The branch holds local `main`. Then
   `gh workflow run ci.yml --ref walk/1.9.7`; it passes on all three platforms.
2. First read `docs/open-items.md` for entries that wait on a walk of that platform. Known now: the
   tab drag (Windows), and for Linux, each launch logs the app's output and process state.
3. One self-contained brief per machine, sent by the main session, with a sample document that has
   `bash`, `console`, `powershell`, Python, Swift and C# blocks, long commands with options, en dashes,
   arrows and a mermaid diagram. With the `drive-app` skill, report only:
   - **S1.** The sample and `examples/kitchen-sink.md`: `hljs.versionString` is `11.13.0`; every
     block of a known language holds `.hljs-*` spans; `--release` in the shell block is inside
     `.hljs-attr`; no console error.
   - **S2.** At three window widths, a script takes every hyphen in the shell blocks that has a
     non-space character after it, and compares the tops of the two characters (a `Range` around
     each, 4 px of tolerance). It fails if the two characters are apart and are not
     across two colours. A pair across two colours is listed and does not fail. On WebKit this is the first
     measurement.
   - **S3.** `document.fonts.check('16px Libron')` is true; a span of `→` in Libron at 100 px is 80 px
     wide (it was not in Libron before); the diagram's labels are drawn in Libron.
   - **S4.** A light and a dark theme: screenshots taken and read.
   - **W1, Windows only.** A tab dragged from one window onto another lands there as a tab.

A failure stops the release and comes back to the owner.

## Task 5: triage and close out

1. Triage with the owner, one item at a time. Recommended: accept each, in `docs/open-items.md` ›
   *Accepted limits*.
   - The colours under 4.5 in the table above. Trigger: the next change to a theme's code colours.
   - 100 KB of one unbroken word marked as Java still takes 19 s. Trigger: the next highlight.js
     bump.
   - A command can still break after a hyphen where two colours meet: 40 places in 493 blocks, 38
     before a `$` variable and two new ones. Trigger: the next change to `holdHyphens`, or a report.
   - What the walk did not cover. Trigger: a report of code
     without colours, or of text that looks wrong in Libron.
2. If W1 passed: *A tab dragged between two windows is unwalked under `windows-sys` 0.101* is ticked
   and moves to `docs/closed-items.md` › *Accepted limits*, with the walk as its closing line.
3. Show the owner the exact backlog text, then archive this plan with a status line and commit:
   `docs: record the Libron and highlight.js bumps`.
4. Remove the rehearsal worktree (`wtv` in the session's scratch folder).

## Task 6: push

1. Squash any fix-up commit from the review into the commit it fixes, rehearsed in a worktree as
   `CLAUDE.md` step 7 says. The hashes of the five files on `main` still match the table.
2. On the owner's go, push `main`. CI passes on all three platforms.
3. Deleting `walk/1.9.7` on origin is its own ask.

Then 1.9.7 goes on by the release skill. Its step 1 was run on 2026-12-16 (no Dependabot pull
request, no alert); the pull requests are listed again right before the version bump.

## Stop and ask

A hash that differs; a file outside a task's list; a gate, CI or walk step that fails.
