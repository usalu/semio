# ⚡️ From the last release to the drawn object

## Start here (state of 25 Dec, ~23:50; the sections below are the history, newest last)

**Goal.** Release → object under 300 ms at 500 objects, undo under 150 ms, no input lost. **Not met.**

### Latest measured numbers (headless Chrome, M-series Mac, other builds running; always note `uptime`)

| | 150 objects | 500 objects | Build |
| --- | --- | --- | --- |
| Release → painted, clicks 600 ms apart | 421 (v17c 442) | 632–758 | 41 on v17c / v18-time guest |
| Release → painted, clicks 20 ms apart | 912 (v17c 1119) | 1150–1436 | same |
| Undo, later ones | 232 | 392 | same |
| Undo, first of a session | ~340 | 735–860 (two outliers ~1270) | same |
| Redo | 278 | 426–486 | same |
| Turns per box, rested / fast | 57–60 / 95–104 | 38–57 / 78–131 | same |

v18c and v19 are **not measured**. v19 is the first page with 40's page half; the guest half of 40 is in the build a3ba57b90dc531cea made (window laws 22/0).

### Where the time goes
Guest turns are ~90 %. Save = export of the whole archive on every edit: at 150 ≈ 143 ms = encoding 95 + copying 25 + writing 20; at 500 the export turn alone is ~170 ms and 1.16 MB cross to the page. Publication turn 60 → 152 ms (20 → 150 objects), owner unknown. First undo after a load replays the whole history (`job-completed` turn 118 / 357 ms, later 19 / 55). One scene page per refresh (40 fixes it, both halves).

### Patches: expected against measured (150 / 500)

| Patch | What | Expected | Measured | State |
| --- | --- | --- | --- | --- |
| `next-page/41-continuations-first` | page fetches before the owed refresh | −50 ms | fast clicks −200 ms, rested none | released with v18 |
| `next-guest/40` + `next-page/40-all-pages-at-once` | all scene segments in one render | −65 ms | — | page half in `w` for v19; not in the live tree |
| `next-guest/45-publication-timing-law` | native timing at 20/150/500 | names the growth | — | queued with a3ba, after the v19 guest |
| `next-guest/46e` | export without the ops text | export 52→35 / 170→105 ms | — | queued |
| `next-guest/47` | warm fold, store half | first undo 340→240 / 735→435 ms | — | queued |
| `next-guest/47b` + `next-page/47b-idle-timer-page` | idle timer: schedule + hidden-tab gate | — | — | pure parts tested (rustc 3/3, vitest 3/3), **not wired**, not in `w` |
| `next-guest/46d` | append writer | export →12 / 30 ms | — | queued, not wired |
| `next-guest/46c` | law: appended histories read like whole ones | — | — | queued |
| `next-guest/46a`, `46b`, `next-page/46-page-archive-delta` | difference transfer, encode cache | ≤25 ms | — | set aside (copying is small) |

### What 47 still needs (the glue)
1. `PluginApp::warm_fold_step(&mut self, ends) -> Result<bool, Fault>` (default `Ok(false)`), in the app impl for the parent store (`ArtifactStore::warm_fold`, held replay beside the store, 16 operations per call until `ends`), and a `warm_fold_step` on `ReferenceSpaceMember` for the children: CAD's history is mostly in the Shape child, so without members it gains little. Members are type-erased, so the held replay must live in the member store; retire it with `retire_pending_replay` in its close path.
2. One `IdleWarm` per instance (`🔌️plugin/🛌️idle-warm`). After each turn: `if warm.arm()` push `Effect::SetTimer { id: idle_warm_timer_id(instance), after_ms: IDLE_WARM_AFTER_MS, repeat: false }` through `push_admitted_effect`.
3. `Event::Timer { id >= IDLE_WARM_TIMER_BASE }` in `📨️event-dispatch`: `warm.fired(quiet, || app.warm_fold_step(ends))`, `ends` = `guest_turn_executing_us() >= IDLE_WARM_SLICE_US`, `quiet` = no other event, command page, load, job or typed operation waiting.
4. `warm.changed()` on load and on edits. Closing an instance already cancels its timers.
5. Never answer `more-work` for it. Laws still to write at the reactor: a command arriving between two slices is answered in the next turn; after enough timer turns the first undo steps the tail.

### How to measure
Tools are in `speed-tools/` (copy them to a scratch folder; profiles must not live in the ticket). Node: `/Users/ueli/.local/share/semio/node/v24.*/bin/node`. One Chrome for all agents: agree with a6d026a51b2c2ca5f or "main".
1. `node fill.mjs` draws into `./profile` against `http://127.0.0.1:8788/` and copies `profile-20`, `profile-150`, `profile-500` (~12 min, 0 lost expected).
2. `MAP=127.0.0.1:<port> node measure.mjs profile-150 http://127.0.0.1:8788/ 6 "" name` then `node report.mjs name.json`. `MAP` points the profile's origin at another server, so one profile serves every build. Delete `profile*/Default/Cache` and `Code Cache` after switching builds, or the old start page asks for files that are not there. A trace: 4th argument `trace`.
3. `bash undo500.sh .` for undo with and without a change (servers on 8796/8797).
4. A page build from a tree: `SITE_TREE=<tree> SITE_STAGE=<dir> SITE_SESSION=<dir> bash ../publish-site.sh bundle && … assemble` (~2.5 min), then serve `<dir>`. Same guest for two pages: same `BOOT_INSTANCE`. A clone of `w` needs its `node_modules` links re-pointed at the clone.
5. Page laws: `bash speed-tools/wtest.sh <test files>` from the tree root (the react vitest config; it only runs files that config includes).

### Reading a run
`report.mjs`: `total` release/key → painted, `guest` time inside turns, `turns`, `effKB` (≈ the archive). `turns.mjs name.json <box>` lists every turn with its events, patches and effects (`== refresh…` are the page's hop spans, `post` what goes to the store worker). Landmarks: the publication turn is the long `continue` turn with a `backbone` message; `command eff=…K` of hundreds of KB is the export; `surface-visible` rows are one refresh; `job-completed` in an undo is the history step. `split.py trace.json [from:to …]` splits a traced window (marks `cap`, `arch`, `held`) into wasm, JavaScript and idle per thread; `prof.py trace.json` lists self time (wasm functions are unnamed: v18 has `GUEST_NAMES=1`, a trace there at 20/150/500 is still owed).

### Open
- Measure v18c against v19 at 150 and 500 (rested, fast, undo, first undo).
- Trace with names; then 45's numbers, then the publication turn.
- Wire 47, then 46d (needs a per-store `HistoryTailWriter`, a wire form for a tail and the worker appending it; converting edits to records stays O(n) until cached).
- Boxes drawn with 600 ms between clicks sometimes never appear (tool stays at "Click or type the height") in runs at 20 and 150 objects on v15; likely the height click snapping to an earlier box, not shown.
- "Loading semio · CAD failed" after switching builds on one origin led to the release layout `r/<hash>/` (`publish-site.ts`, `check-site.py`, laws `site-update-run.mjs`, `publish-sequence-run.mjs`, `reload-record-law.mjs`).
- Guest sources: never edit `~/.sbc/s` (running build); patches against it, compiled in `~/.sbct/s`, one build at a time.

## Measured on :8788 (site-v15), 25 Dec 14:46–14:50

Headless Chrome, 1400×900, one box per case, median of the successful boxes. Four `rustc` processes were building at the same time (load 3–6): **repeat before comparing**. Profiles with 5 and 135 boxes drawn into the house (20 and 150 objects). 500 objects not measured in this round (long-session run of v15: 1.0–1.3 s up to 515).

"Rest" = 600 ms between the clicks; "fast" = 20 ms, so the last release waits for what the earlier clicks started.

| | 20 rest | 150 rest | 20 fast | 150 fast |
| --- | --- | --- | --- | --- |
| Release → painted | 497 ms | 610 ms | 1005 ms | 1120 ms |
| of which inside guest turns | 447 | 562 | 912 | 1010 |
| Guest turns | 57 | 59 | 127 | 126 |
| Waiting for earlier turns | ~0 | ~0 | ~500 | ~510 |
| Page main thread: parse + stringify + GPU upload, long tasks | ~2 ms, none | ~5 ms, none | ~3 ms, none | ~7 ms, none |
| UI patches received | 45 KB | 108 KB | 85 KB | 158 KB |
| Effects received | 34 KB | 342 KB | 49 KB | 356 KB |

| | undo 20 | undo 150 | redo 20 | redo 150 |
| --- | --- | --- | --- | --- |
| Key → painted | 169 ms | 219 ms | 194 ms | 256 ms |
| of which guest turns | 135 | 191 | 148 | 211 |
| Turns | 32 | 32 | 43 | 42 |

## What the time is

- **The guest.** 90 % of the time is turns of the guest's worker (one after another). Page reconciliation, scene parsing, GPU upload and paint are a few milliseconds together. CPU profile of the worker over one commit at 150: WebAssembly 372 ms, JavaScript glue 125 ms (largest single function: the byte-by-byte list lift `_liftFlatU8`, 13 ms). The site has no function names, so the Rust owners are not identified.
- **Turn chain of one click-release** (150, rest), times from the release: the command 0–100 ms (3 turns); one publication turn 101–239 ms (**138 ms**; 60 ms at 20); replies and a first refresh 240–312; a second command chain with a 332 KB effect 315–480; more refreshes 495–600; **the object appears at 600 ms**, at the end of the whole refresh, not with the first patch after the commit.
- **Grows with the number of objects:** the publication turn (60 → 138 ms), one command turn that returns the whole saved state as an effect (6 → 53 ms; the page passes 340 KB on to its store worker), and the bytes of that effect and of the world patch (≈2.2 KB per object). The turn count does not grow.
- **Does not grow and is most of it:** about 450 ms of turns at 20 objects.

## Lost boxes seen (not yet explained)

In the "rest" case the second and third box did not appear within 15 s, at 20 and at 150 objects, while the three "fast" boxes did. The height click may snap to the box drawn just before (zero height); the notice and a screenshot are recorded in the next run. Until then this is **not** shown to be either a probe artefact or a product fault.

## Turns of one box, 150 objects, rested clicks (25 Dec 15:17, three `rustc` building; release → painted 734 ms in this run, 57 turns)

| # | From release | Guest ms | What it is | Needed before the object shows | Grows with objects |
| --- | --- | --- | --- | --- | --- |
| A | 0–59 | ~55 | `worldPointerUp`: command admission, three turns | yes | |
| B | 59–211 | 152 | publication: child edit + document edit, history transition to the backbone (1.3 KB) | yes | yes (60 ms at 20) |
| C | 213–285 | ~72 | typed-operation result pages and their acks, history rows (3 KB, one turn 32 ms) | no (the refresh waits for the result today) | |
| D | 286–334 | ~35 | refresh 1: all four windows + patch ack; brings the Shape window the **names** of the changed scene segments | Shape window only | |
| E | 334–345 | 10 | one command | no | |
| F | 345–501 | ~155 | **saving**: `localDocumentArchiveCapture` → the guest exports the whole document (340 KB), the page hands it to the store worker | **no** | **yes** (6 → 53 ms in its largest turn from 20 to 150) |
| G | 501–563 | ~50 | end of F, acks | no | |
| H | 563–612 | ~50 | refresh 2: four windows, then engagements, measures, tools, catalogue | no | |
| I | 616–643 | ~25 | three commands | no | |
| J | 643–668 | ~27 | refresh 3: four windows, first scene page (instances, 48 KB) | yes, Shape only | yes (bytes) |
| K | 671–723 | ~50 | refresh 4 and 5: **one scene page per refresh** (13 KB, 2.6 KB) | yes | |
| L | 723–734 | | DOM and paint | yes | |
| M | 737– | | refresh 6 and ~20 trailing command turns (1–3 ms each) | no | |

Needed for the object: A, B, a part of D, J, K ≈ 300 ms. Not needed: C (partly), E–I ≈ 350 ms, of which saving is the largest.

With fast clicks (127 turns) the same chains of the two earlier clicks and their refreshes run before the last release's own.

### Proposed steps
1. **Page only:** show first, then save: the archive capture starts once the screen has caught up (bounded, so that a row of clicks cannot postpone it), flushed when the page is hidden. Expected −155 ms at 150 (more at 500). Cost: the document is written about as much later as the object shows earlier than today's end of the chain; to be measured, and the loss window stated.
2. **Page (+ check of the guest):** ask for all missing scene pages in one refresh of the one window instead of one page per refresh. Expected −50 ms and −10 turns.
3. **Guest (v18):** the publication turn and the whole-document export: find the Rust owners with a `GUEST_NAMES=1` build; save increments (the worker appends the history transition it already receives and checkpoints the archive rarely).

## Corrections after the instrumented run (25 Dec 15:33, seven `rustc` building; release → painted 650 ms)

- **One scene page per render is the guest's rule** (`🔌️plugin/🪟️window`, `scene_surface_from_pages`), so fetching all pages at once is not page only → guest patch 40.
- **Show first, then save is not done.** v15 posts the archive at ~501 ms and shows the object at ~734 ms: every visible box is already on its way to the store. Showing earlier than the export opens a window, and the history transition the page holds carries no child content, so no small record can close it. It needs the guest to save the child delta.
- **Why the pages come late:** the first refresh publishes at 332 ms, a full refresh that was already owed starts 3 ms later, before React has asked for the pages, and sits behind the export (339–467 ms). The pages are fetched only after it (551–636 ms).

## Changes waiting to be measured or compiled

| Change | Where | State |
| --- | --- | --- |
| 41: the page fetches a publication names run before the other owed refresh (at most 8 in a row) | `next-page/41-continuations-first.patch` (page, against `~/.sbc/w`) | unit laws green on `w` (coalescing 51, tree windows 23, ingress gate 26, input-order 24); **not in `w`**, not measured in a browser, not type checked. Expected gain ~50–60 ms of 650 at 150 |
| 40: every requested scene segment in one render | `next-guest/40-all-asked-segments.patch` | dry run applies on `~/.sbc/s`; **not compiled, not run**; the page half (ask for all at once) is not written |

## Patch 40, corrected (25 Dec evening, not compiled)

- `every_requested_segment_arrives_in_one_publication` failed because of 40: it reserved a full 128 KiB page for every further segment. It now charges each asked page's own text; the first is always sent, the others while nodes and reconcile credits last.
- The two canvas laws fail by reading also without 40 (confirmation run pending): `content_chunks` ends the lane in a second segment holding only `]` (pinned by the lane-chunk fixtures), and the laws read segment 0 only. They now read and compare every segment.

## 45: the publication turn (analysis, no patch yet)

By reading, no owner can be named for 0.7 ms per object (60 ms at 20, 152 ms at 150). Candidates: the child store applying the edit to a whole model snapshot; decoding or digesting every object of the changed pane for the new revision; hashing the history for the content revision (linear, but too cheap to explain it alone). A patch now would be a guess. Needed first: one `GUEST_NAMES=1` release build of the current guest and one trace of this turn (`P/speed.md` profile script), or a native timing law over 20/150/500 objects in `~/.sbct/s`.

## 46: saving only the difference (design)

What is stored does **not** change: the store worker keeps writing the same whole archive, so v15, v16 and v17 documents open unchanged and there is no migration. Only what crosses from the guest to the page changes.

- **Parts.** An archive is a list of parts: the parent's genesis pack and history, and per member its genesis pack and history. Genesis packs never change.
- **Histories are not append-only.** A history is `document, edits…, transitions, composition, conflicts, viewer, commit`; a new edit goes before the transitions. So the difference of one part is *keep the first K bytes, then these bytes*.
- **Cursor.** The page sends, per part, the length and digest of what the worker holds. The guest answers per part `unchanged`, `keep K + tail`, or `whole`.
- **Splice.** The worker builds the new parts from its last written archive, checks each part's digest and writes the archive as today. Any mismatch, a first save, a reload or an import asks for the whole archive.
- **Order.** Unchanged: the save is requested at the same moment and posted before the object is shown. The kill test is the acceptance.
- **Step A** (transfer): the guest still encodes everything and sends only the tails. **Step B** (work): it keeps the encoded edit records and the dictionary state per store, so only new records are encoded. How much of the ~155 ms each step removes is not known; the export turns must be split into encoding and transfer first.
- **Laws.** Splice of (old parts, difference) equals the whole export byte for byte after draw, undo, redo, delete, import and reload; a wrong cursor is answered with `whole`; a TypeScript splice agrees with the Rust one on one fixture.

## 46: what is written (25 Dec 19:10)

| Patch | Holds | Checked |
| --- | --- | --- |
| `next-page/46-page-archive-delta.patch` | joining a difference (`👷️worker/📁️folder/🧮️delta`): digest over the joined archive before anything is handed to the writer, the counter of whole-archive requests, laws that break off after every op | 17 laws green (own vitest run; no repository config includes this folder yet) |
| `next-guest/46a-guest-archive-delta.patch` | step A: cutting the difference (`🏪️store/🧮️archive-delta`), fixture shared with the page | module and cases checked with `rustc` alone; the crate's tests not built |
| `next-guest/46b-history-encode-cache.patch` | step B's history share: an export takes the already encoded edit records over (`encode_history_cached`), byte for byte the fresh one | not compiled |

Atomic replacement and two tabs: the joined archive goes into the existing `persistFolderArchive`, which writes in one transaction, one tab at a time (Web Locks), and refuses when the store holds something other than what this worker read or wrote.

Not written: the guest's export command answering a difference and its wire form (schema first), the worker's message for it, using 46b from the store's export (it still converts every edit before encoding). Not measured: how the ~155 ms split into encoding, copying and writing.

Found: the history format already supports appending (`history_tail`, `append_edit`). A store that appends would make the guest's work O(change) without a cache, but the stored bytes would no longer equal a whole export; that would be a change to what is stored and is not taken.

## 45: native timing law (`next-guest/45-publication-timing-law.patch`)

Written, not compiled: `one_more_object_is_timed_at_20_150_and_500_objects` in the CAD `backbone-commits` laws (ignored; run with `--ignored --nocapture`). It times the whole native commit, not the single publication turn.

## 46, append route (examined by reading, 25 Dec; nothing built or run)

**What exists.** The history format takes appends today: `history_tail` / `resume_after_commit` write new dictionary, edit and transition records under a commit of their own, the native sync stores histories that way, and `🧪️tests/🔬️unit/➕️history-tail` holds appended files equal to whole ones by `decode_history`.

**Readers (by reading `~/.sbc/s`, the source of the v17 line; v15 and v16 sources not compared).**
- New guest, old documents: they are whole files; nothing changes for them.
- Old guest, appended file: `decode_history` walks every frame and checks each commit's chain; the retained decoder of the browser load takes dictionary deltas anywhere (base = entries so far), edits after transitions and several commits (`RetainedSprVerification` verifies commit by commit); the member opener rejects only a second document record and only marks the history as no longer initial. No reader found that needs a single commit. **Not proven** until a v15, v16 and v17 build each opens an appended file.
- A second tab on the old page: one tab writes at a time (Web Locks) and the writer refuses when the store holds something else than it last read or wrote (`external-divergence`, shown as not saved). It cannot append to or half-overwrite the file.

**What appending does not give for free.**
- `history_tail(stored, next)` decodes both whole files: O(document), worse than today. O(change) needs a tail writer that keeps per store the dictionary, the edit ordinals, the last commit (chain, sequence, offset) and how many edits and transitions are written, and converts only the new ones. Not written.
- The archive is not one history: each member sits behind a length prefix. The store worker would append the tail to that member's history and write the whole blob again, in one transaction as today.
- Not an append (a record changed or gone, composition, conflicts or viewer differ): the whole archive is asked for, and counted.

**Folding into a whole file.** The first save after a load or reload is whole anyway (the worker holds no base of the new guest); inside a session when the appended file would be a quarter larger than the last whole one. Folding is an ordinary whole write: a browser that dies during it leaves the appended file, which opens.

**Law** `next-guest/46c-append-route-law.patch`: 500 appends with undo records between equal the whole history, and a torn last append never reads in part (not compiled). Document, undo and redo follow from equal logs for the parser that takes a log; the retained decoder is a second implementation and still needs its own comparison in a browser or a store-level law.

## Browser round 25 Dec 19:58–20:30, v17c (:8799), same guest and same 150-object document for both pages

**Split of the save** (150 objects, rested box, two traced runs, load 4–10): capture request → whole archive posted 212 / 219 ms. Of the export itself (≈143 ms from the first export turn to "held by the store"): **encoding in the guest ≈ 95 ms** (wasm 86 ms in the export turns), copying ≈ 25 ms (JavaScript glue of the worker ≈ 23 ms, its `_liftFlatU8` 10 ms; page ≈ 5 ms), writing ≈ 20 ms (first run; 9 ms second). Cutting a difference (46a) can gain at most the copying share; only encoding less (46b, or appending) removes the large part.

**41 against v17c, 150 objects** (release → painted, median of 3 boxes per run; load as `uptime` 1 min)

| Run | Page | Load | rested | fast | undo | redo |
| --- | --- | --- | --- | --- | --- | --- |
| b1 | v17c | 8.1 | 423 | 1119 | 224 | 282 |
| c1 | 41 | 4.9 | 472 | 895 | 222 | 259 |
| c2 | 41 | 3.6 | 421 | 912 | 232 | 278 |
| b2 | v17c | 3.1 | 442 | 960 | 235 | 263 |
| b3 | v17c | 2.6 | 449 | 1225 | 263 | 285 |
| c3 | 41 | 4.1 | 356 | 941 | 277 | 318 |
| **median** | v17c | | **442** | **1119** | **235** | **282** |
| **median** | 41 | | **421** | **912** | **232** | **278** |

Turns with fast clicks: 124–126 without 41, 95–104 with it. Rested clicks and undo/redo: no difference beyond the spread. `input-order-run.mjs` on the 41 build: 8/8 at 10 and 120 ms spacing and every rest case 3/3, nothing lost, no stale prompt. 140 unit laws green. **41 is now in `~/.sbc/w`** (not in the live tree).

**500 objects** (drawn from the 150 document with the 41 build, 350 boxes, 0 lost; one run per page, 2 boxes per case, loads not equal)

| Page | Load | open | rested | fast | undo | redo |
| --- | --- | --- | --- | --- | --- | --- |
| v17c | 10 | 21.6 s | 691 | 1364 | 386 | 428 |
| 41 | 5 | 22.7 s | 632 | 1325 | 786 | 471 |

One undo run of 41 is far above the baseline (786 against 386 ms, median of three); not repeated, so not explained. Each edit hands 1.16 MB of effects (the whole archive) to the page at 500 objects. Goals: under 300 ms to the object and under 150 ms for an undo are **not met**.

## Release safety (25 Dec, for the v18 bundle)

- **Layout.** Start page, icons, licence text and `cad-assets` keep their names; everything else is served from `r/<content hash>/`. `cad-assets` stays because saved documents name those files by URL; publishing a changed file under an old name is refused.
- **Previous release.** `publish` keeps exactly what the pushed branch (`origin/HEAD`, read only) holds, also the flat folders of v15; releases that only lay in the folder are dropped. Site 204–214 MB with two releases (110 MB each). Recommendation: keep one.
- **Recovery.** An inline script in the start page: a missing or wrong file before the editor is up reloads past the cache, after it only a notice with a button (English and German). One automatic reload per ten minutes, record `sessionStorage["semio.reloads.automatic"]`, shared with the restart after a stopped guest.
- **Framework line.** The packed loader resolves part paths from the site root (`w` and live).
- **Laws.** `publish-sequence-run.mjs` (5 ok), `site-update-run.mjs` (all ok: v15 → new and new → newer, at once / within / after expiry with max-age 20 standing for 600, full and partial cache, previous release gone, broken release, open tab), `reload-record-law.mjs`; `check-site.py` fails v17c and passes the new layout.
- **Not tried.** The real GitHub Pages; a saved document through the update (the v18 checks cover old documents); a worker file failing in an open tab.

## Undo at 500 objects, with and without 41 (25 Dec ~21:20, same v18-time guest, same document, three runs each, load 3–7)

Each run: open, draw two boxes, then undo/redo three times. Undo in ms, first / second / third:

| Run | with 41 | without 41 |
| --- | --- | --- |
| 1 | 1288 / 392 / 423 | 734 / 407 / 391 |
| 2 | 1268 / 383 / 391 | 857 / 404 / 478 |
| 3 | 737 / 393 / 389 | 738 / 385 / 397 |
| second and third, median | **392** | **401** |

- Later undos and all redos (426–783, first one highest) are the same with and without 41.
- The **first** undo of a session is the slow one in both builds. Its two long guest turns are the `job-completed` turn (356–371 ms in the normal runs) and the whole-archive export (168–187 ms).
- Two runs with 41 took about 1.27 s for it. In them every guest turn was about 1.8 times slower (691–695 and 300–320 ms) with the same 32–33 turns and 10 surface renders; the third run with 41 equals the runs without. A slower machine moment fits this, the page change does not; what slowed the guest is not identified.
- The earlier 786 ms was a median of three undos of one run, taken under such a moment.

## Order after the 500-object round (25 Dec night): expected and, later, measured

| Work | Patch | Expected at 150 / 500 objects | Measured | State |
| --- | --- | --- | --- | --- |
| Export without the thrown-away ops text | `next-guest/46e-archive-without-ops-text.patch` | export ~52 → ~35 / ~170 → ~105 ms (a third of encoding, a guess) | — | written with a 500-edit byte law, queued, not compiled |
| Warm fold after a load | `next-guest/47-warm-fold-store.patch` (store half) | first undo ~340 → ~240 / ~735 → ~435 ms | — | store method and 500-edit law written, queued, not compiled; **the idle driver is not written** |
| Append writer | `next-guest/46d-history-tail-writer.patch` | export → ~12 / ~30 ms | — | writer and 500-edit law written, queued, not compiled; not wired |
| Publication turn timing | `next-guest/45-publication-timing-law.patch` | no speed change | — | queued |

**Callers of the text (46e).** Only the two archive paths change: the parent in `ChildComposition::document_archive` and each member's `envelope_pack_bytes`, both of which kept `pack` and `spr` only. `print_document_pack`, `print_document_pack_sealed` and `snapshot_pack` still print the text for the `ops` export, the space table, the config stores, the codec laws and the tests. The archive bytes are the same by construction, and the law checks it. The text printer's checks of the message ledger are also made by the history printer.

**Warm fold, what is written and what is not.** `ArtifactStore::warm_fold` replays one slice per call into an owner the caller keeps, restarts when an edit or undo changes the revision, and never stands in a history step's way (an undo meanwhile does what it does today). Held memory is one replay: the same prefix snapshots a replay keeps anyway, at its stride. Not written: the reactor's idle step that calls it only while no command, pointer press or load waits, with slices of at most 10 ms (by its deadline callback), for the parent store and each member store.

## 47: the idle step (by reading; not written)

- **Who starts a slice.** A new lowest rung of the instance maintenance ladder (`🪜️maintenance-ladder`, beside `MaintenanceUnit::TimeTravel`), stepping `ArtifactStore::warm_fold` for the parent and then each member (a `warm_fold_step` on `ReferenceSpaceMember`, since members are type-erased). The instance keeps the held replay and retires it on close.
- **How idle time is asked for.** Not with `more-work`: the page's settle loops wait while a guest says it has more to do, so a background job would hold the boot refresh and every command after it. The guest arms a wake (`next_wake`, ~16 ms) and answers `idle`; the host turns the wake into a turn, and anything a person did meanwhile is queued before it.
- **What counts as idle.** The turn carries no event, command page or cold-pair page; no document load, spawned job or typed operation is runnable; no deferred reprojection waits and no transaction is open (the last two `warm_fold` checks itself).
- **Slice length.** `ends` answers true once the turn has executed 10 ms (`guest_turn_executing_us`), so the longest wait a click or press can meet is one slice.
- **Interruption.** A turn with input does not step the rung. An edit, undo or remote change moves the content revision, so the held replay is retired and started again. An undo before the end does exactly what it does today. Letting that undo finish the held replay instead of starting over would only ever shorten it; left for later.
- **Bound.** One held replay per store, one store at a time: its prefix snapshots at the replay's stride.
- **Laws.** A click in the middle is answered in the next turn; after enough idle turns the first undo steps the tail; an edit in the middle restarts; no turn without input answers `more-work` for warming alone.

## 47b complete as written (26 Dec, night): not compiled, not run

Replaces `47` and the earlier schedule-only `47b`. One patch: `next-guest/47b-idle-warm-schedule.patch` (dry run clean on `~/.sbc/s`), page half `next-page/47b-idle-timer-page.patch` (dry run clean on `w`, vitest 3/3 earlier, not in `w`).

**What changed against the "What 47 still needs" list.** No held replay. `warm_undo` folds the applied history forwards in the store's prefix snapshot ring, one edit at a time until the slice ends, so parent and members need no new owner and no close path, and an edit between two slices keeps what was folded. Once the projection before the tail is there, one more slice proves the fold, so the first undo is a tail step (no log fold, no replay).

**Wired.** `PluginApp::{idle_warm, idle_warm_key, idle_warm_step}`; `VcsArtifactApp` steps the parent store and each member; `drive_idle_warm` at the end of every turn that answers idle; the timer id is kept from the task executor; `IdleWarm` lives in the maintenance cursors. No timer while no store has two applied edits.

**One wait.** A slice ends once its turn has executed 10 ms. Not sliceable: a single edit's fold (a large import), and the proof slice (one fold of the event log).

**Laws.** `idle-warm/🧪️tests` (timer, quiet turn, slice length, fixture); store `a_warmed_store_answers_like_a_cold_one` (500 edits, slices of one edit, undo or edit in the middle, warmed first undo folds nothing). The reactor law (a command between two slices) is a browser law over the real guest: `speed-tools/idle-warm-law.mjs <saved profile> <host:port>` — not run yet, it needs a guest with 47b. (The mounted-runtime CAD test binary does not compile on this Mac.)

**To run** (a3ba's queue): `cargo check` of the CAD editor, the two law groups, and the reactor laws that count effects of a settled turn (a new `SetTimer` effect may appear in them).

**Expected** (not measured): first undo 340→~240 ms at 150, 735→~435 ms at 500; a click meanwhile waits ≤10 ms plus one edit.

## v19 against v18c (26 Dec 02:25 to 03:24, headless Chrome, median of three runs, load 4 to 15)

| 165 objects | v18c | v19 |
|---|---|---|
| release → object, clicks 600 ms apart | 385 ms (385, 375, 566) | 424 ms (424, 426, 423) |
| release → object, clicks 20 ms apart | 1108 ms (1057, 1108, 1484) | 1166 ms (1166, 1237, 1108) |
| undo | 263 ms (260, 263, 780) | 256 ms (256, 260, 254) |
| redo | 340 ms (340, 303, 560) | 296 ms (300, 296, 290) |
| open, all objects on the real windows | 12.8 s (15.9, 12.8, 10.2) | 11.6 s (12.9, 11.6, 10.7) |
| of which reading | 9.1 s | 7.1 s |
| of which boot | 2.6 s | 3.2 s |

| 415 objects | v18c | v19 |
|---|---|---|
| open | 19.9 s (21.8, 18.9, 19.9) | 19.6 s (20.2, 19.6, 19.1) |
| of which reading | 14.9 s | 14.5 s |
| of which boot | 2.8 s | 2.9 s |

Undo figures are all later undos of a session (the first one was not separated: 47b is in neither build). The third v18c run ran at a higher load (its 566, 1484 and 780 ms).

**500 objects: not measured, because the document does not open.** `edits400` grown to 500 objects in v18c (`grow.mjs`, 0 lost, saved, 1,281,546 bytes) fails on reopening in v18c (3 of 3) and v19: `plugin.document-load.failed`, "document archive parent hydration stood still for 30 s in RetireHistory while its turns spent fuel…". The stored bytes are kept; the editor shows "This document could not be opened completely".
