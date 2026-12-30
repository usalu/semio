# Wave 3: browser persistence and five PDF editor features

## Patches

Apply in order from the repository root with `patch -p1`. All five applied to the live tree of 2026-12-24 with `stack-patches.py` without failure or fuzz. No live Rust or TypeScript file was edited.

| Patch | Content |
| --- | --- |
| `1-browser-persistence.patch` | Documents persist in the browser without a server (see `INTERFACE.md`). Domain-neutral. |
| `2-picture-fit.patch` | Pictures above the insert limits are re-encoded smaller. |
| `3-view-memory.patch` | Page and zoom are remembered per document. |
| `4-presentation-fullscreen.patch` | Presentation fills the screen; arrows, space, page keys, Escape. |
| `5-extract-all-images.patch` | All images of the document in one action, with progress and cancel. |

## What was run

On the stacked result of all five patches, with the pinned bun: 96 tests in 9 files, 0 failed.

| Suite | Proves |
| --- | --- |
| `📁️folder/🌐️browser/🧪️tests/🟦️.test.ts` | The same contract vectors against the dev server middleware and the browser endpoint; reload; blobs; 507 and 503; compare-and-set (with a stand-in lock, bun has none). |
| `📁️folder/🌐️browser/🧪️tests/🟦️.browser.test.ts` | Real headless Chromium (Playwright): vectors over IndexedDB; corrupt bytes read as unreadable and stay; documents and blobs survive reload and closed tabs; two tabs, one stores, one is refused; BroadcastChannel notice. |
| `💽️browser-documents/🧪️tests` | A then B then reload; interrupted reopen; failed document; corrupt archive; first boot with the example and the next boot; band text in en and de. |
| `📎️local-folders/🧪️tests/💾️autosave` | The previously unimplemented law, 8 rows. |
| `🗜️raster-fit` | 4000x3000 JPEG and PNG above 8 MB end within 512 KiB (codec: sharp/libvips). |
| `🧠️view-memory`, `🎦️presentation`, media intake | Unit laws. |

TypeScript: `tsc` on the persistence change against the live baseline showed no new error (105 errors in both, all pre-existing) after three real ones were fixed. The last run on the stacked result was killed for memory (signal 15), for both the patched and the baseline side.

Rust: every touched file parses (`rustc -Z parse-crate-root-only`). Nothing was compiled; no cargo command was queued. The Rust tests added by patches 2, 3 and 5 have never run.

The tests were run with bun directly, not through `repo test-file`, which fails here (`exact declared managed workspace generation path required`).

## Not proven

- No running app: neither the shell hooks (attach on boot, recent list, conflict band, load-effect protection, reopen-failure callback) nor any of features 2 to 5 was exercised in a built site. The React hook `useBrowserDocumentsV1` itself has no test; its decisions are tested as pure functions.
- The browser test has no store worker: the worker's write queue, lock and failure codes are unexercised.
- Feature 3 relies on the canvas scene arriving with the new meta layer; feature 4 on the browser accepting full screen after the guest round trip.

## Image size finding

Picker, paste and drop all reach the same ceiling: 512 KiB per file (`IMAGE_MAXIMUM_BYTES`), and 262,144 pixels for PNG. The 24,546-byte inline ceiling belongs to the data-URL import path, which the picker does not take. An ordinary photo was refused. Patch 2 makes it insertable by re-encoding it in the browser (opaque: JPEG, longest side at most 4096; transparent: PNG at most 262,144 pixels). The original bytes are not kept. Keeping an 8 MB original needs a paged JPEG source graph in the guest, which was not built.

## PNG export

Already in the tree: `ExportWork` reports stage `export-png` and stops between steps when cancelled. No patch. Not exercised here.

## Limits to know

- Superseded by patch 6: `browser:data` now needs `browserDocuments: true`.
- Clearing site data or a private window loses the documents. Patch 7 adds deletion of documents; blobs are never removed.
- A `loadDocument` whose content carries the identity of an already stored document shows the stored one again.
- Recovering content after a conflict is by export; there is no in-place merge choice.
- "Extract all images" starts one download per image; the browser may ask to allow multiple downloads. Images that cannot be encoded are counted in the notice.
- Presentation keys and view memory apply to any canvas that declares the records; the wgpu shell implements none of patches 1 to 4.

## Withdrawn

The first design (a separate recovery journal with a "recover" offer) was replaced by patch 1.

## Follow-ups (after patch 1 landed)

Apply `2` to `7` in order on the live tree; all applied without failure or fuzz. Final run on live plus patches 2 to 7: 109 tests in 10 files, 0 failed. `tsc` against the live baseline showed no new error for patches 2, 6 and 7 (the variant files report `browserDocuments` as unknown only because the check resolves the unpatched builder). No cargo command was queued.

### (a) Photo quality: the limits are not raised

This is not done. No constant can be turned:

- `IMAGE_MAXIMUM_BYTES` is `PNG_GRAPH_MAXIMUM_BYTES`, 512 KiB (`🖼️image-route/🦀️.rs:5`, `📦️foreign-artifacts/🦀️.rs:359`).
- `📬️format-work.rs`, JPEG branch: reads the whole file into one `Vec`, requires that length to fit one turn's copy grant, and emits one mutation that carries the whole stream.
- `RAW_MEDIA_BYTES` is `COMMAND_MAXIMUM_BYTES`, 8 MiB, below 10 MB, and command and result packs have the same ceiling, so a 10 MB image cannot travel as one mutation.
- PNG: `PNG_GRAPH_MAXIMUM_PIXELS` is 262,144, the source graph has 16 parts of 32 KiB, and `lower_source_plane` allocates the whole file and all samples contiguously at save. The decoder itself admits 16,777,216 pixels and 64 MiB.
- The canvas preview carries images as data URLs inside the scene.

What it takes: a JPEG source graph like the PNG one (32 KiB parts under one digest) with resolver, saver and preview; reading the media source in chunks over several turns; an own media ceiling of at least 16 MiB; for PNG more parts and pixels, and a save path that streams. This is new guest Rust against the retained-grant accounting. It needs a compile slot and was not written blind.

Patch 2 is reworked so that nothing is ever reduced silently: above the limit the person is asked, with size, limit and target pixels, in English or German; declining inserts nothing. The reduced copy is still visibly lossy for print. Whether to land it or keep refusing until the guest lane exists is a product decision.

### (b) Native builds (patch 6)

New builder option `browserDocuments`. Exact change for a site variant (`✏️s/🧑‍💻dev/🎭️variants/<name>/🏗️builder/🌐️vite/🟦️.ts`): add `browserDocuments: true,` to the object passed to `createFrameworkOsDevConfig`. Patch 6 does this for `📘️stdio-pdf` and `🗒️note`, so the note site keeps working when the patch is applied whole. Any other build gets no browser storage. No packaged native build of the React shell was found in the tree.

### (c) Delete and storage use (patch 7)

"Delete" in the recent list, with a confirmation row (Keep has focus), removes the bytes, then the catalog entry and the remembered folder. The band shows "used of quota" from `navigator.storage.estimate()`. Tested: deletion logic over the endpoint, refusal keeps it listed, real IndexedDB delete in Chromium, band markup in en and de. Not tested: the clicks. Another tab that still has the deleted document open writes it again on its next edit. The band, and so the usage figure, appears only while there is a stored document that is not open.

### (d) End to end

Waiting for the static site.

## Faults of the first static site (FAULTS.md), fixed in the live TypeScript

Probes: `T/probe-tabs.ts <none|relay|notice|both>` and `T/probe-title.ts <variant> [guard]`, run with bun against `http://127.0.0.1:6261/`.

### 1 A second tab killed the idle tab

- Cause: not the archive re-read. The per-document relay between tabs (`🏪️store/👷️worker/🚪️artifact-open/🟦️.ts`, `channel.onmessage`, fed by `♻️artifact-lifecycle/🟦️.ts:173` and `:211`) hands the other tab's operations to the guest beside the folder read-back, and the guest traps with `malformed PdfMutation … bad magic`. Reproduced on the site; with only the relay muted the idle tab shows the new text and takes input; with only the folder notice muted it still dies.
- Fix: a document kept in a folder no longer takes the relay (`🔀️tab-relay/🟦️.ts`). Hub documents, unbound documents and config facets keep it.
- Dev server: the same code, so by reading the same fault. Not run. Note: the relay is artifact-neutral; whether note's guest also traps was not tested.
- Still open, guest side: the guest cannot ingest a relayed PDF operation. Hub collaboration uses the same ingest and was not tested.
- Stale tab with unsaved edits, with relay and notice muted on the site: the band appears, its own text stays, a further insert is accepted.
- Tests: `🔀️tab-relay/🧪️tests` (5). The built site with this exact change has not been run; muting the listener is the equivalent experiment.

### 2 Browser lost while opening from the list

- Not reproduced: `sweep-persistence.ts library-en` passed the open and ended normally. The renderer is large from the start (1.3 GB after boot, 1.9 GB peak process, 2.1 GB tree), which makes a kill under load plausible; no cause is shown and nothing was changed for it.
- The run did show another defect: after opening the first file from the list, a reload reopened the second one. Cause: the local-folder facet orders bindings by document id (`🎚️config/…/📎️attach-local-folder/🟦️.ts`), and the autosave law took the last as the most recent. Fix: the shell notes the document each program shows and reopens that one (`💽️browser-documents`). Tested as logic, not on a rebuilt site.
- That sweep also reports `DEBUGREFUSE` console errors from the old PDF modules' Save.

### 3 Title empty after a reload

- A committed title is not lost: on the site it survived reload in five orders (title first, title last, on a reopened document, on an opened file, immediately).
- It is lost when the field was typed in but not left: the field commits on blur, and a reload drops the draft. Reproduced.
- The test through stored bytes was not written: the archive holds the title encoded, and the real encode and decode are Rust, which was not built.
- Fix: leaving the page while a field holds an uncommitted draft now commits it and asks before leaving (`commitPendingDraftV1`, mounted in `useBrowserDocumentsV1`); hiding the tab commits it. Shown on the site with the same handler injected: after staying, the title is stored and survives. Accepting the prompt at once still loses the draft, because the prompt blocks the page.

## A quick reload marked the reopened document unopenable (blocking), fixed in the live tree

- Cause: `💽️browser-documents` set one device-wide reopen mark and cleared it only by a 10 s timer. Any second boot inside that time, from a reload, a close or another tab, read it as a crash and skipped the document for good.
- Fix (`💽️browser-documents/🔖️reopen-marks`): a mark per tab, tab liveness by Web Locks; released on `pagehide`, hidden and `freeze`; cleared as opened when the read-back is held and two frames have painted; two crashes in a row skip, a success resets. Storage keys are new (`.v2`), so documents wrongly marked by the old build open again. A skipped document shows a lasting notice with "Try again" (en, de); choosing it from the list retries. A program already edited before the reopen keeps its edits and is not replaced; the notice offers the stored one.
- Tests: logic suites (band, marks, plan, autosave law) pass; in headless Chromium with real `Page.crash`: 5 quick reloads, 4 quick close and reopen, 3 tabs one second apart, one crash, two crashes, crash-success-crash. The browser never restored from the back/forward cache, so that path is covered only by dispatched `pagehide`/`pageshow` events.
- Not proven: the hook itself in a rebuilt site. Edits typed in the milliseconds between the start of the attach and the arrival of the stored content are still replaced.

## Three faults after reload (password, undo, unconfirmed title)

### Password-protected document
- Cause: passwords live only in guest memory; after a reload `original_security` refuses the Save. The refused Save also leaves the plugin actor terminal (every later input is refused until another reload).
- Live (TypeScript): the generic "could not be saved" notice is replaced by a band (EN/DE) with "Enter password" and "Save without protection". Both restart the document, then run `set-encryption` (password asked twice, never stored) or `remove-protection`, then Save.
- "Enter password" protects anew: AES-256, the typed password as open and permission password, everything allowed. It is not a check against the original password.
- `remove-protection` after a reload was verified on the served site (unencrypted file saved). The `set-encryption` path, and that its password is redacted from the stored command log, are unverified until the site is rebuilt.
- Found: the "Protect document" dialog has no fields, and confirming it saves an UNPROTECTED file. Patch `WAVE-4/recovery/1-protect-dialog-fields.patch` (parse-checked, not compiled).
- Not written: real re-authentication. It needs `/Encrypt` and `/ID` persisted with the snapshot (schema change) or read from the retained original, plus a guest command taking the password and calling `custody::retain`.

### Undo after reload
- The history IS in the archive. It was unused because each page minted a new actor id and a store undoes only its own actor's edits. Reproduced; with a stable id undo reverts after a reload.
- Fix: a shell with browser documents keeps one actor id per device (`deviceSessionIdV1`). Documents edited before this change keep their old ids and stay not undoable.
- Still open: the undo control stays enabled when only foreign edits remain.

### Unconfirmed title
- A focused text field now commits after a 1.5 s typing pause, and also on `pagehide`. A reload within 1.5 s still depends on the leave prompt / `pagehide`.

### Tests
- `bun test` browser-documents + reopen marks: 36 passed.
- vitest `Interpreter` text-control law: 8 passed (new pause-commit case); whole Interpreter file 263 passed, 2 failed (world-3d scene lane cases, not touched).
- `tsc` on the touched files: no errors in them (40 elsewhere).
- Probes `probe-undo.ts`, `probe-password.ts`, `probe-tabs.ts` in Chromium on the served site (old build).
- Two tabs (served site, `probe-two-undo.ts`): undo in the first tab reverted the second tab's later edit, in both tabs. A side effect of the per-device actor id, not a design decision.
