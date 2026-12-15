# Remove the description-list guard Plan

> **Status (2026-12-15):** done as `eed996d`, exactly the diff below. Gates on Windows: format and
> clippy clean, 219 tests passed. The change review had no findings. Ruled A: the headless timing is
> enough. Two limits accepted at triage, both with a trigger (`open-items.md`). Not pushed when this
> was written.

**Goal:** a Markdown document with more than 5,000 definition lines shows its definition lists as
lists. Today the app reads them as plain text.

**Spec:** the owner's ruling of 2026-12-15 (`docs/open-items.md`, *The description-list size guard
may no longer be needed*): remove the guard, as a change with its own plan, which first times a
large list in the window.

## What the guard does

`options()` in `src-tauri/src/render.rs` turns description lists off for the whole document when
`details()` counts more than `MAX_DETAILS` (5,000) lines that start with `: ` or `~ `. Such a line
is counted wherever it stands, in a code block too, so a document can lose every definition list
without holding a long one. Up to 5,000 the extension is on, so nothing changes for those
documents.

## Findings (measured 2026-12-15 on Windows 11, `main` at `910aa89`, comrak 1.3.0)

### What it was made for is gone

It was written on 2026-09-26 (`e904196`) against comrak 0.55.0, which parsed the whole list again
for each term after a blank line. `T`, `: d`, blank line, repeated; debug builds:

| comrak | 5,000 terms | 20,000 terms |
|---|---|---|
| 0.54.0 | 1.8 s | 40 s |
| 0.55.0 | 1.8 s | 38 s |
| 0.56.0, 0.57.0, 0.59.0 | 34 to 38 ms | 138 to 144 ms |

On 1.3.0 the new test below, which renders 20,000 terms, takes 0.19 s in a debug build. The open
item says "comrak before 1.2"; it was before 0.56.

### The largest files the app takes

The app's own `render.rs` with the guard off, built with the release's `opt-level`, link-time
optimisation and panic setting. Each file is 4 MB, the limit for Markdown (`MAX_MARKDOWN_BYTES`).
Three renders each; "peak" is heap.

| 4 MB of | Render | Peak | Result |
|---|---|---|---|
| Terms with a blank line between | 1.3 to 1.5 s | 1,146 MB | 56 MB of HTML |
| Terms with none between | 1.1 s | 1,081 MB | 33 MB |
| One term, many details | 1.0 s | 593 MB | 39 MB |
| Terms in a quote | 0.8 s | 599 MB | 32 MB |
| Details holding a list | 1.2 to 1.3 s | 1,137 MB | refused, over 64 MB |
| *Shown today:* `*a* ` | 1.3 s | 1,205 MB | 49 MB |
| *Shown today:* bullets | 1.0 to 1.2 s | 660 MB | 48 MB |
| *Shown today:* paragraphs | 1.0 s | 655 MB | 63 MB |

So no definition list costs more memory than emphasis does today, and none takes more than about
0.2 s longer. Ticking a box or copying a section parses again, and took 1.0 s at most. The 64 MB
limit on HTML stays.

The guard is also easy to pass today: `details()` does not count a line holding only `:`, and 4 MB
of those render today in 1.0 to 1.5 s before being refused as too large.

**Other shapes.** 8,000 random repeated units were each rendered at 20 KB and 160 KB; none took
over 50 ms at 160 KB. Eight grew by 20 to 25 times for 8 times the input, so all eight were run
again at 0.5, 1 and 4 MB, where each grew in step with size: 1.1 to 1.4 s and at most 1.2 GB at
4 MB, as emphasis takes today. One of the eight makes a definition list; the rest are text.

Ten shapes a random draw rarely makes were run at the same three sizes: nested definitions, chains
of `: ` on one line, quotes and `> : `, footnotes, tables and code blocks in a definition,
definitions in a list, and CRLF. Each grew in step with size, and none took over 1.2 s or 650 MB at
4 MB.

The review that asked for the guard set it at 5,000 because `toggle_task` ran on the main thread
(`docs/archive/reviews/code-review-2026-09-25.md`). It no longer does: it and `section_source` are
`async` commands, so a slow parse does not hold the window.

### Laying out the page

Headless Edge, which shares its engine with WebView2, with the app's `base.css` and the app's own
way of filling the page (`innerHTML`). The HTML was `render.rs`'s own, `data-sourcepos` included.
Not the app's window: no theme, no tabs, and none of what `app.js` does after a render.

| Document | Elements | Parse HTML | First layout | Layout after a width change |
|---|---|---|---|---|
| 5,000 terms, today's limit | 10,001 | 8 to 9 ms | 24 to 38 ms | 15 to 24 ms |
| 143,000 terms, 1 MB | 285,715 | 0.2 to 0.3 s | 0.8 to 1.0 s | 0.4 to 0.6 s |
| Bullets, 1 MB, shown today | 250,001 | 0.2 to 0.3 s | 2.0 to 2.6 s | 0.6 to 1.1 s |
| Paragraphs, 1 MB, shown today | 333,333 | 0.3 to 0.4 s | 1.1 to 1.3 s | 0.5 to 0.8 s |
| 599,000 terms, 4 MB | 1,198,373 | 1.4 s | 4.4 s | 2.7 s |
| Bullets, 4 MB, shown today | 1,048,577 | 1.2 s | 9.9 s | 3.6 s |
| Paragraphs, 4 MB, shown today | 1,398,101 | 1.8 s | 5.4 s | 3.0 s |

A definition list is lighter to lay out than a bullet list of the same file size, which the app
shows today.

### Not measured

- The app's window, on any platform. The Windows VM's session could not be reached from this one.
- Layout in WebKit (macOS, Linux). `app.js` notes one stall there on a flat list of 350,000
  children, and already works around it (`placeAt`). A bullet list is the same flat shape and is
  shown today, so a definition list should be no worse (reasoned).

## Ruling

**Is the headless timing enough, or is the app's window timed first?** The spec says "in the
window", and this was not. **Ruled A by the owner, 2026-12-15.**

- **A. The headless timing is enough.** The window already shows bullet lists and paragraphs that
  are heavier than any definition list of the same file size.
- **B. A walk on the Windows VM first.** It needs the owner to reach the VM's session, and a
  temporary `walk/*` branch pushed for it.

Recommended: A.

## Chosen without asking

- The guard is removed, not raised: no size was found where it helps.
- The table guard stays. comrak still pads short rows, which is what it is for.
- The comment above the limit says "about a sixth of a second at the limit, optimised": 156 to 165 ms on
  1.3.0 in an optimised build (`docs/archive/plans/dependabot-prs-34-35.md`).
- The test is replaced, not dropped, so that a comrak bump that brings the slowness back fails the
  suite. 0.55.0 would take about 38 s against its limit of 5 s.
- The commit has no prefix, so it appears on the release page: a reader can see the change.

## Task 1: the change

On the owner's go. The main session makes it, on `main`.

1. Apply this to `src-tauri/src/render.rs`, and nothing else:

````diff
diff --git a/src-tauri/src/render.rs b/src-tauri/src/render.rs
index d5e84fc..13e383c 100644
--- a/src-tauri/src/render.rs
+++ b/src-tauri/src/render.rs
@@ -25,11 +25,9 @@ pub const MAX_HTML_BYTES: usize = 64 * 1024 * 1024;
 pub const TOO_MUCH: &str =
     "This document is too much to show: rendered, it comes to more than 64 MB.";
 
-/// Past these, a document is parsed without tables or description lists and
-/// those lines read as text — see `table_cost` and `details`. About a third of
-/// a second each at the limit.
+/// Past this, a document is parsed without tables and those lines read as text
+/// — see `table_cost`. About a sixth of a second at the limit, optimised.
 const MAX_TABLE_PADDING: usize = 500_000;
-const MAX_DETAILS: usize = 5_000;
 
 /// The options every parse of `md` uses — the render, `toggle_task` and
 /// `section` alike — so the line the page sends back is read against the
@@ -42,7 +40,7 @@ fn options(md: &str) -> Options<'static> {
     o.extension.tasklist = true;
     o.extension.autolink = true;
     o.extension.footnotes = true;
-    o.extension.description_lists = details(md) <= MAX_DETAILS;
+    o.extension.description_lists = true;
     // comrak's own heading ids go behind the same prefix our `HeadingIds`
     // writes, so the two render byte for byte alike (see
     // `repeated_headings_get_comraks_ids_quickly`). The href stays the bare
@@ -111,17 +109,6 @@ fn row_cells(line: &str) -> usize {
     (pipes + tail).saturating_sub(lead).max(1)
 }
 
-/// Lines that could open a description's details: `:` or `~` then a space or
-/// tab, once quote markers and indentation are off.
-fn details(md: &str) -> usize {
-    lines(md)
-        .filter(|l| {
-            let body = l.trim_start_matches([' ', '\t', '>']).as_bytes();
-            matches!(body, [b':' | b'~', b' ' | b'\t', ..])
-        })
-        .count()
-}
-
 /// comrak's heading ids, made in linear time. Its own anchorizer tries `-1`,
 /// `-2`, … from 1 again for every repeat of a slug, so 20,000 identical
 /// headings took 12 s; this remembers where each slug got to. Every suffix
@@ -1261,13 +1248,14 @@ fn main() {}
         assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
     }
 
-    /// Blank-line-separated terms made comrak reparse the whole list for each
-    /// one; past `MAX_DETAILS` the lines read as text.
+    /// A long description list is a list, parsed in linear time. comrak must not
+    /// reparse the whole list for each term after a blank line.
     #[test]
-    fn a_description_list_past_the_limit_reads_as_text() {
-        assert!(render("T\n: d\n").contains("<dl"));
-        let md = "T\n: d\n\n".repeat(MAX_DETAILS + 1);
-        assert!(!render(&md).contains("<dl"));
+    fn a_long_description_list_renders_quickly() {
+        let t = std::time::Instant::now();
+        let html = render(&"T\n: d\n\n".repeat(20_000));
+        assert_eq!(html.matches("<dt").count(), 20_000);
+        assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
     }
 
     /// Markdown gets the ceiling JSON has: `[^1]` comes to ~80 times its size.
````

2. `git diff --numstat` says `10 22` for `src-tauri/src/render.rs` and names no other file.
3. Gates, from the repo root; rehearsed in a worktree, all passed:
   - `cargo fmt --manifest-path src-tauri/Cargo.toml --check`
   - `cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets --locked -- -D warnings`
   - `cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked`: 219 passed
4. Commit locally: `Show very long definition lists as lists, not plain text`

## Task 2: review and triage

1. Change review loop, with a reader who did not write the change, until a pass finds nothing.
2. Triage with the owner, one item at a time:
   - **The window was not timed** (ruled A), and WebKit's layout was not measured.
     Recommended: accept in `docs/open-items.md` › *Accepted limits*, with the trigger "a report of
     a large definition list that is slow or stuck".
   - **A weakness in another test, which the open item also holds:**
     `table_cost_never_undercounts_padding` would not count a padded row that ends in trailing
     whitespace. Closing the item would lose it. Recommended: accept in the same place, with
     the trigger "when `table_cost` or that test is next changed".

## Task 3: close out

1. Show the owner the exact backlog text first: the open item moves to `docs/closed-items.md` ›
   *Deferred*, ticked, with a closing line naming the commit and the comrak version the slowness
   ended in; and the two entries from triage, as ruled.
2. Move this plan to `docs/archive/plans/` with a status line. One commit with the entries:
   `docs: record the removal of the description-list guard`.
3. Remove the rehearsal worktree (`wtg` in the session's scratch folder).
4. On the owner's go, push both commits. CI runs, since `render.rs` changed; it passes on all three
   platforms.

## Stop and ask

A gate that fails; a diff other than the one above; CI failing on any platform.
