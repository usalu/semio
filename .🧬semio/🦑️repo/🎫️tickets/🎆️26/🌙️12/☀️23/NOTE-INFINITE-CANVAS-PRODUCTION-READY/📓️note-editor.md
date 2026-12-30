# note-editor

## 2026-12-25 (03:xx) browser proofs, lost worker during a load, stored copies, leaving

- Proven on 6081 (02:39): two tabs with different notes reload each into its own; same note, edits in both, each undo takes back its own; close all, reopen: last used. Mid-load (485 KB note) with keys, synthetic pagehide and tab close: record byte identical, no second record.
- Fixed, unit tested only: a worker lost during a load was taken for a choice, so the new instance booted the example over the kept note. It now says the opening failed, keeps the record, loads nothing in its place; a kept but unopenable note boots `unopened`, never the example. My 24-picture note (1.0 MB) loaded fine on 02:39, so the fault was not reproduced.
- `stored-copies.patch` applied; delete asks first; a copy that cannot be deleted keeps the entry and says so.
- Leaving the page asks on a drafted field or an unsaved state including editor custody, not while a document is still opening.

## 2026-12-25 (night) title after reload, blank startup document

- A reopened document that was kept under a name (an opened or imported file) names the browser tab again (`boot-attach` test).
- The keeper stores a new document only once something was put into it or it was edited (`worthKeepingV1`, `keeping` fixtures): an untouched startup blank is neither stored nor listed. Blank entries already listed stay.
- Open: a note's own title (rename) never reaches the shell, so the tab cannot name it; the guest would have to publish it.

## 2026-12-25 (night) watch: work units are not progress

- "Stalled" (retry, save as file, empty document): no counter at all for 30 s. "Unusually long" (retry, save as file; nothing is broken off): only the guest's work units rise for 60 s. Progress is the load's n of m, pages accepted and a change of phase. Fixture `🥾️boot/🧪️tests/🧫️fixtures/🔣️opening.json`; unit tested only.
- 6081 (02:16:41) panics at boot: `note_contract()` (524288, 32768) against the proof rows (65536, 4096) in the editor. Reported, not edited.

## 2026-12-25 (night) opening a stored document: state, watch, ways out

Unit tested only; no site with it yet.

- From the first moment "Opening <name>…" is on the boot canvas and in the tab title, with the program's stepped load (n of m) and, before that, pages and work units from `commandStallWatch` (reported once a turn holds its lane for 5 s).
- 30 s without any counter moving: "try again", "save as a file", "open an empty document". After a load dropped as superseded: 3 s.
- While it is opening: the load gate holds document inputs back (delivered to the loaded document), save and export are refused with a notice; a failed or abandoned opening closes the stored session, so nothing can be written over the record.
- The silent hang had a real path: a read-back that threw in `📬️document-event-messages` never reached the boot; it now does, as does "superseded".
- Not covered: a manual check-in command (held by the gate only if it is a mutation), opening after a dead actor (native lane).
- Touched outside the two modules: `🧵️backbone-worker/📬️document-event-messages`, `📤️document-transfer-tabs/🔸️document-transfer-ref`, `🖼️canvas-footer/🔸️canvas`.

## 2026-12-25 (night) keeping documents: replace, boot, tabs, overlay

Proven on the site (6081 builds up to 01:38): New; New then reload; Import of an archive, also over the same cleared document; the sample chosen over a cleared note survives a reload; .md/.html/.json/.png dropped on the canvas; a 364 kB note with six pictures survives two reloads; an unreadable record is left untouched, is named, can be saved as a file, and no blank record is stored; no empty-state overlay over an open document (1440 and 390, sampled by a MutationObserver).

Only unit tested (no new site yet): one actor id per open tab (Web Lock pool `semio.device.sessions`), last shown document per tab.

- A load that replaces a kept document writes the archive over the stored record (`replaces=1`), one IndexedDB put; the record counts a generation up and contexts that knew the earlier one are refused until they open it anew. No flag on `Effect::LoadDocument` is needed. Blobs named by hash stay; a load with a new document id keeps the old document as a recent one.
- A stored document is waited for without a time limit.
- My own regression of 00:55-01:05 (every boot after reload blank) is covered by `🧪️tests/🟦️.boot-attach.test.ts`.
- The six failing tests: five outdated fixtures (no `openSecretPrompts`, no `controllerId`, the effect now awaits the operation outcome), one binding without a path (guarded).
- Open: notices for damaged/oversized files dropped on the canvas not verified; an oversized archive says "unreadable", not "too large" (📤️document-transfer-tabs, PDF's lane); editor reopening is the native lane's; the two-tab journeys on the next site.
- Touched outside my two modules: 🏪️store/👷️worker/📁️folder (browser endpoint, poll), 📤️document-transfer-tabs/🔶️scope, 🧭️pinned-chrome, 📋️panel-hosting/🔶️brand, 🔒️identity-document-ports/🪪️identity-and-directory-state.

## 2026-12-25 boot order landed (React shell)

- Landed: `💽️browser-documents` (`🟦️.tsx`, `🟦️.ts`, `🥾️boot/**`), `📋️panel-hosting/🔶️brand`, `🔎️command-bar/🔶️scope`, `🖼️canvas-footer/🔸️canvas`. Site on 6081 rebuilt from the live tree with the old guest module; the canvas is not empty.
- Proven by `🐍️boot-journey.mjs`: first visit shows the sample; two reloads show only the stored note from the first frame with blocks (0.9-1.6 s); no boot toast; typed text stays; `?example=demo` wins.
- Open: see the report to the coordinator (example pick over a note, drop/import/New, sample on a cleared note: `🐍️boot-clear-sample.mjs`).

## 2026-12-24 note title, kanban, stepped export (written, not compiled)

- Title: command `renameNote {value}` (one `rename-note` edit), title row at the top of the inspector without a selection and of the outline; downloads already take the title. Sample titled Welcome / Willkommen; `check-sample-note.mjs` passes. The shell has no guest document-title surface; the canvas document JSON already carries `title`, so the host lane can publish it through `SetWindowTitleContext` (today only World3dHost does).
- Kanban: add column (`addColumn`), rename (`columnTitle:{id}`) and delete (`removeColumn:{id}`, also removes its cards) are already preview regions with labels on the board; no widget change.
- Export: the SDK has segmented downloads (`ArtifactOutputChunks` + `ArtifactDownloadOutput` from a media export job, as in raster), but `write_png`/`write_pdf` in `🚪️io/🖌️render` run to completion in one call. Missing: resumable painters there (a step function over the scene's nodes and raster rows), then a note export job like raster's for progress and cancel.

## 2026-12-24 find, sample note, canvas camera (written, not compiled)

- Find: plugged into the framework find surface (`UIFind`, mod+F, fuzzy ranking already folds case and accents). The canvas document carries `findItems` (`UIFindItem`: id, block name, plain text of every visible block, kind); new command `revealBlock {blockId}` moves the active canvas camera there. For the host lane: the ink canvas must call `setFindItems(findItems)` and `setOnFindItem` (dispatch `revealBlock`, select the block). The framework surface shows a result list (at most 20) with arrow-key picking; it has no match count and no next/previous, which would belong in it, not in note.
- Sample note: `📚️examples/🎬️demo-session/🖼️assets/🔣️sample-{en,de}.json` (13 blocks, overlap checked by `🐍️write-sample-note.py`), loaded by `setActiveExample demo` in the view's language. The host loads it only into a fresh, unshared document and reattaches a stored folder afterwards; that ordering needs a browser proof. The old `🖼️assets/🎬️demo/🗣️.dsl.semio` remains the manifest example text and should be regenerated from the en sample once the crate compiles.
- Camera: `retained_window_config_target` makes `addBlock`, `revealBlock` and the pencil commands use the active canvas window (without it they read a default camera). `addBlock` now publishes on the config lane too.

## 2026-12-24 editor UI batch

Changed (`✏️editor/**`, its labels, mirrors, action-cohort fixture):
- Insert: catalogue and `addBlock` args come from `NoteWidgetRegistry`; every `note.*` kind has a canvas utility named by its kind id; new ink event `{operation:"addWidget", widget, x, y, width?, height?}`; canvas document carries `insertables` (id, label, icon, category, categoryLabel); `addBlock` without x/y lands in the camera view and cascades.
- Inspector: document settings with no selection; with a selection shared geometry/flags (`patchBlocks`, empty ids = selection), widget option rows (`setBlockOption`), mixed values, arrange buttons.
- Outline: kind names and icons, show/hide and lock row actions, rename field for one selected block.
- Export: `saveDownload {format, scope}` (12 formats, note/selection/frame), file named after the note, base64 for binary, no longer destructive.
- Arrange: 18 commands with keybindings; utility hotkeys V H P E T N S C F.
- Pen: window config `pencil {color, opacity}`, `setPencilColor`/`setPencilOpacity`, canvas document `pencilColor`.
- Removed dead `navigatorEngagementInput` and the navigator "Select all" input (it faulted: the navigator declares no interaction domain). Engagement texts localized.

For the host lane: utility id = kind id for widget kinds; place with `addWidget`; read `insertables` and `pencilColor` (RGBA) from the `ink.document` JSON and use `pencilColor` for new strokes.

Run: python re-run of the action-cohort census rules: all equal (bun is not on this shell's PATH). `check -p semio-s-artifact-note-note-v1 --lib` (log `note-editor`): queued at about 17:30, still waiting at 19:28 behind the PDF lane's `batch2-browser-2`. NOTHING has been compiled, and no Rust test has run.

Open:
- After the check: `test -p semio-s-artifact-note-note-unit-tests` and `-v1`.
- Export runs in one command step: no progress or cancellation in the UI.
