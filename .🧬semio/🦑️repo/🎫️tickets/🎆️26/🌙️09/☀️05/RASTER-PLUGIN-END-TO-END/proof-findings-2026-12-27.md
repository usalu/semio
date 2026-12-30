# 🔭️ Raster browser proof, December 27, 16:54–17:19 CET

**Candidate:** module published 16:49 (release, `optimization: omitted`, component 353 MB) with the interface from snapshot b6d2f9fb9b16, bundled from `~/.l/raster-bundle`. Local proof only: no license notices, never published. Served copy: `~/.l/raster-proof-failed/p`. Automated proof: **failed** (stops in `raster-drawing-gate.ts:17` after 180 s). Start times and memory belong to the unoptimised core and are not product figures (ready in 5.4–5.6 s).

Screenshots: `🗑️generated/proof-shots/` (`NN-*` first walk, `bNN-*` second, `c01-*` third). Scripts: `site/explore-proof.ts`, `-2.ts`, `-3.ts`.

## Works

| Check | Result |
|---|---|
| Start, shell, Composite, Navigator, panels | yes (`01-start.png`) |
| Import PNG (adds a layer) | yes, three layers |
| Export PNG, SVG, PDF, GIF, JPEG | a file is produced; content not checked |
| Undo and redo by keyboard, after an edit | yes: the imported layer goes and returns |
| Tool keys b, e, m, v | yes: paintBrush, paintEraser, selectMarquee, selectLayers |
| Brush stroke with the pointer | visible on the canvas (`10-brush-stroke.png`) |
| German | yes, menu bar and `lang=de` |
| Close and keep the Navigator closed; narrow 420 px and back | yes (second walk) |
| Imported layer after reload | present, but see failure 4 |

## Failures

| # | Exact text | Where | Patch in the ticket? |
|---|---|---|---|
| 1 | `shell.documentTransfer.load-failed … AppChannelClient.loadDocumentArchive(s.raster.raster@1/*#editor): module.vcs: native encoding refused: original work requires its original caller loan` | on start (Demo), on `File > New` | **yes, not in live:** `document-load-caller-loan.patch`, guard `demo-load-bare-identity-law.patch` (`notes-load-ready-identity-work-2026-12-24.md`). The l2n whole patch does not contain the message, only `with_turn_identity`. |
| 2 | `input #1 setActiveExample refused: not-applied (user window=raster-composite) — document-load.failed`; banner `Example Demo could not be opened: Not applied — the document is reopening. Try again.` | start, Example picker | follows from 1 |
| 3 | banner `"Editor" could not be loaded; the previous document is unchanged.` while the canvas goes **blank**; after reload it stays blank in that profile | `File > New` | load: as 1. The blank canvas under a "unchanged" message is a separate interface fault; no patch found |
| 4 | `a folder read-back could not be restored … loadDocumentArchive … original caller loan`; banner `… wird nicht gespeichert: Das gespeicherte Dokument konnte nicht geladen werden …` | reload | as 1. **Saving is off after a reload** |
| 5 | `SemioFaultError: document archive operation identity is already live or its fixed slot is occupied` | right after the first failed load | no patch found; probably the failed load leaving its slot held (not proven) |
| 6 | `shell.documentTransfer.export-failed … document-archive.read-back-failed`; banner `The document archive could not be reopened. To export your work, choose a content format.` | `Export Document` | no patch found; reads the archive back through the failing load, so probably 1 |
| 7 | banner `"p128x128.png" could not be opened as a document.` (the layer is added all the same) | PNG import through the file input | text occurs in `import-busy-notice-on-l2n.patch`, `l3-browser-documents-port.patch` and the l2n whole patch; not checked that they fix it |
| 8 | `input #16 selectPixels refused: dispatch-failed (gesture window=raster-composite) — app.message: raster-selection-source-changed`; banner `Image edit failed: The edit could not be applied. Try again on the current image.` | marquee active, click on the canvas; the banner stays | code `raster-selection-source-changed` occurs in the compositor patches (`bounded-compositor-a-on-l3.patch`, `tiles-complete-on-l1.patch`); not checked that they fix it |
| 9 | `An unknown error occurred when fetching the script.` and one `HTTP 404 /🧾️packed.json` | page load | `packed.json` belongs to `l3-browser-documents-port.patch`; the script error is not attributed |
| 10 | the system's dark scheme changes nothing (background stays `rgb(247, 243, 227)`) | theme | not judged: the theme is set by `View > Set Theme…`, which opens (`c01-set-theme.png`); no other theme was applied |

## Not verified

- Undo of a **brush stroke**: the walk drove Undo through a menu label the harness does not find ("UndoThere is …"); the keyboard check ran after an import only.
- WebP, TIFF, BMP and JSON export: the harness answered one request late after JPEG, so those four lines cannot be attributed.
- Document import, editable project archive (blocked by 1 and 6).
- Exact pixels of import, draw, undo and redo (the automated gate never got there).
- Another theme; window splitting and `Set Layout…`.

## Not product faults

- The first start failure (`Cannot set properties of undefined (setting 'accepted')`) was a shard worker generated 14:58 from a half-replicated source; regenerated, and `site/shard-current.ts` now refuses a stale one at the link and Vite stages (it is published without a receipt, which is why nothing noticed). The assertion at `raster-release-browser.ts:48` in that run was only its consequence.
- Composite and Navigator "vanishing" after a resize in the first walk: the script's second Close button was Composite's.

## After the proof (17:20–17:45 CET): edits in live, none run in a browser yet

| # | Cause found | Change | Checked |
|---|---|---|---|
| 3 | New's own failure path already keeps the previous document (the new instance is destroyed unpublished). The banner came from a second document load on the new instance, through the generic load effect, whose text says "previous document unchanged"; the blank canvas is the new empty document | none; the next proof asserts both outcomes | not reproduced |
| 7 | the import compared the document right after its operation was **admitted**, not after it landed | `…/📥️document-load-effects` judges through `🛬️import-outcome` | 5 cases |
| 8 | a marquee release always dispatched `selectPixels`; a success never cleared the error | `…/🖌️Paint2dHost/✍️editing`: a click deselects quietly (`🖱️marquee`), one retry on the current source, the banner clears on success | 7 cases; host file parses |
| 9a | the shard's packed-core loader probes for `🧾️packed.json` | the static packer publishes an empty manifest | pack tests 13/13 |
| 9b | `An unknown error occurred when fetching the script` appeared only in the embedded browser pane; three headless runs did not log it | none | attribution unproven |

Linker afterwards: 4 imports of files that are not on disk (`🫀️view-signs` twice, `📑️Tabs/navigation.ts`, `🌊️water/🎨️material`), none from these edits; `host-outcome.test.ts` cannot load because of the Tabs one.

## Next proof

- Harness: menu entries are matched through number, shortcut and description; an export counts only with the asked format (`site/harness.test.ts`).
- Already in the full suite (`raster-release-browser.ts <site>`): exact pixels of import, stroke, undo and redo; editable project archive; JPEG, WebP, PDF, SVG downloads; 12 MP import, flatten, merge down, reload.
- Added, not yet run (`site/raster-followup-gate.ts`): import without a failure notice, marquee click, WebP/TIFF/BMP/GIF/JSON by file signature, document export and import, reload with saving on, New, theme, window menu and narrow window.
- Tree for the next release: `repo tools exec --light bun -- "$T/site/bundle-tree.ts" ~/.l/raster-bundle-2 <new snapshot>`, then `release-chain.ts --root=~/.l/raster-bundle-2 --inventory-source=<snapshot>` (new stage `artifacts` copies the staged artifacts into the mounted cache and regenerates the shard worker). The inventory still needs a framework lock that `--locked` accepts.

## Later, 17:26–17:40 CET

- The four missing imports were a half-delivered change (not the l2n merge): brought in from the hub with backups; linker 2,374 modules, 0 problems.
- **3, fixed:** a failed or cancelled first load of a new document no longer claims the previous one is unchanged. The shell reopens the previous kept document; without one it says a new empty document is open, is not being saved, and that earlier work is under `File › Recent Documents` (`new-document-unloaded`). `host-outcome.test.ts` 10/10 (its fake shell predated the per-shell refactor and failed every case). Not run in a browser; it rests on the load running through the generic load effect, as the console trace of failure 3 indicates.
- **9b, open.** `An unknown error occurred when fetching the script.` Seen only in the embedded browser pane. Reproduce: serve a packed site (`site/serve.ts <packed> <port>`), open it in the Claude desktop browser pane, read the console. Headless Chromium (`site/explore-proof*.ts`) does not log it. The likely request is the update worker registration (`🚀️boot/🛡️update`), unproven.
