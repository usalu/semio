# Wave 4: product faults on the new build (http://127.0.0.1:6262/)

`T` = the ticket folder. Each entry: what a user sees, steps, evidence, suspected place, severity, TypeScript or Rust. Found by the browser sweeps of `T`.

Already assigned before this file, not repeated here: redaction and "Remove hidden information" not applied (owner-not-current); encrypted document after a reload; undo after a reload; unconfirmed title; edit in the 120-page file not painted; the image-heavy PDF does not open.

## W4-1 Arabic cannot be typed, and a second, confusing notice follows the refusal

- User sees: typing Arabic into an ordinary document changes nothing. A notice explains that Semio includes no Arabic font; directly after it a second one says "The app has not confirmed completion. Check the result before trying again."
- Steps: open a PDF without an Arabic font, Insert text with `مرحبا بالعالم`.
- Evidence: `T/🗑️generated/new-15` (`journey.json` notices, `en-typing-Arabic.png`).
- Place: the refusal is `stdio.pdf.no-arabic-font` (intended, documented limit). The second notice is the generic `completion-unconfirmed` of the React shell after a refused command (not traced to a line).
- Severity: minor. Fix: TypeScript (the second notice); an Arabic font would be a product decision.

## W4-2 Extract pages fails when a page holds a picture with a colour profile

- User sees: "Extract pages" with `2` or `1;2-3` downloads nothing. No notice was on screen a few seconds later.
- Steps: open a PDF whose pictures use an ICCBased colour space (here two JPEGs placed by PyMuPDF), run Extract pages.
- Evidence: `T/🗑️generated/new-15r` (`console-extract-en-en-US.log`: `stdio.pdf.page-edit: the extracted pdf could not be written: pdf: unsupported: foreign PDF artifact pdf:s.stdio.icc:sha256:… has not been admitted`; `en-extract.png`). Fixture `T/🗑️generated/fixtures/wave3/pictures.pdf`. "Extract all images" of the same file works.
- Suspected place: `🧱️base/✏️editor/🖼️page/✍️authoring/🦀️.rs` `ExtractJob::advance` (about line 1575-1580): `carry_image_sources` carries the image objects into the new document but not the ICC profile they reference; `🚪️io/📦️foreign-artifacts/🦀️.rs:333` then refuses.
- Severity: serious (profiles are common in photos and scans). Fix: Rust.

## W4-3 A refused Save of a signed or certified file only says "The file could not be saved."

- User sees: the generic sentence; not that the certification forbids the edit, nor that "Remove Signatures" would save an unsigned copy.
- Steps: open a certified file (level 1), fill its field or add a note, Save.
- Evidence: `T/🗑️generated/new-17` (`journey.json`: notice `shell.documentTransfer.file-save-failed|The file could not be saved.`, console `stdio.pdf.save-declined-signed`). The refusal itself is correct for level 1.
- Suspected place: `🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` `saveNaturalFile` catch (about line 497) replaces the plugin's sentence (`✏️editor/📄️document/🚨️faults/🦀️.rs:247-249`) with the generic notice.
- Severity: serious (a user cannot tell what to do). Fix: TypeScript.

## W4-4 Edits that a certification permits cannot be saved

- User sees: in a file certified for form filling (level 2) or for comments (level 3), filling a field or adding a note looks fine; Save answers "The file could not be saved." and nothing is downloaded.
- Steps: open the certified file, fill the field `note` (levels 2 and 3) or add a note (level 3), Save File.
- Evidence: `T/🗑️generated/r63-wave` (notices and screenshots `en-certified-*.png`); files `T/🗑️generated/fixtures/wave3/certified-{2,3}.pdf`, signed by openssl, one page, no dangling references; openssl verifies them. Console on 6262: `stdio.pdf.save-declined-signed`.
- Suspected place: `🧱️base/✏️editor/💾️native-save/🧱️program.rs:191` or `:211` (`SaveCause::Signed`: the change takes no incremental route, so the certification check at `:221` is not reached).
- Severity: serious (a certified form cannot be filled and saved). Fix: Rust.

## W4-5 Attaching a 1 MB file never finishes; Save stalls afterwards (site 6265)

- User sees: "Add file…" with a 1,000,000 byte file does nothing, no notice; a following Save produces no download. After a reload the attachment is not there; the editor then works again.
- Evidence: `T/🗑️generated/large3` (`console-large-attach-en-US.log`: `attachment has held stdio-pdf#2's lane for 5000 ms … continuation 866/96`, `natural-file.save-stalled:persist`). Stored record unchanged (2,307 bytes), nothing overwritten.
- Suspected place: the attachment job (`stage: continuation`, guest status more-work never completing); not traced to a line.
- Severity: blocks publishing (silent loss of the user's action, Save blocked). Fix: Rust (job) and TypeScript (a notice on stall).

## W4-6 Merging a 6 MB PDF kills the document actor (site 6265)

- User sees: "“merge-5mb.pdf” could not be opened as a document." Then nothing works: every input is refused and Save fails until the page is reloaded. The merge is lost.
- Evidence: same folder, `console-large-merge-en-US.log`: `file-import.envelope: The file arrived with an invalid chunk envelope, or is larger than one document may be`, `pageerror: actor-close.native-retirement-pending`, then `actor-poll.terminal`. Stored record unchanged.
- Suspected place: the file import envelope check of the merge picker path, and actor retirement after that refusal (framework); not traced to a line.
- Severity: blocks publishing (a refusal destroys the session until reload). Fix: Rust/framework.

## Release condition: remove the diagnostic

The engine test build of wave 4 carries `T/WAVE-4/large/2-overflow-names-its-site-DIAGNOSTIC.patch`. **Before any release build, remove the diagnostic:** `python3 T/WAVE-4/integrated/land-wave4.py revert-diagnostic`, then check that `retained clone byte progress overflow at ` no longer occurs in `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs`.

## W4-7 Touching an object on a page with 200 KB of content kills the document, also after a reload (site 6265)

- User sees: "The operation was refused (actor.poll.failed) … operation output payload extent exhausted" when dragging one square on a page whose content stream is 206 KB. Nothing moves; Save and every further input are refused. After a reload the unmoved page shows, but the first actions fail the same way and nothing can be saved.
- Evidence: `T/🗑️generated/large3` (`console-large-move-en-US.log`: `original-turn.semantic member.publication: operation output payload extent exhausted`, `actor-close.native-retirement-pending`, then `actor-poll.terminal`; `move-2-reloaded.png`). Fixture `T/🗑️generated/fixtures/large-edit/content-200kb.pdf` (35 KB file). The stored record (242,820 bytes, written when the file was opened) is unchanged.
- Suspected place: the publication payload bound (`member.publication`) in the plugin reactor; not traced to a line.
- Severity: blocks publishing (ordinary drawings and plans cannot be edited, and the stored document cannot be saved out). Fix: Rust/framework.

## W4-8 A document with many edits between two check-ins does not reopen after a reload (site 6265)

- User sees: "The last document could not be reopened. It is still stored on this device; an empty document is open." and "The folder was detached because its document was not loaded". The work is not on screen and cannot be saved out.
- Steps: open a 2 KB PDF, make 320 small edits (arrow keys, with undo and redo), let the editor idle, reload.
- Evidence: `T/🗑️generated/many2` (`journey.json`, `many-after-reload.png`, `console-many-edits-en-US.log`: `plugin.document-load.history-invalid … original transition dependencies exceed declared fields`; `stored-320.json`: record 400,016 bytes, 647 records, intact before the reload).
- Cause (Note's reading of the stored record, which corrects the first guess that undo was it): the automatic check-in (`commitCheckpoint "auto"`) is a history transition that names every edit since the previous check-in; the loader refuses more than 128 (`🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:55`, `…/📡️spr/📜️history/🛬️decode/🔀️transition/🦀️.rs:44`). The record holds one transition of 5,008 bytes; the undo and redo transitions are 62 bytes each. The same cap counts the operations of one edit (`…/🛬️decode/🧵️edit/🦀️.rs:59`).
- When a check-in happens: 20 s without an edit, 200 uncommitted edits, or switching to another document (`🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts:427-428`, `🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:75`).
- Severity: blocks publishing. Fix: Rust (framework, every app); the cap is 131,072 in the build now running.

## Known limitation, not before the release

- **Second tab lags after a very large edit.** The guest sends at most 64 messages or 1 MiB at a time; the rest leaves with the next action, because nothing wakes the outbound queue after an acknowledgement (read by both sessions, `BackboneMessage::Ack` is dropped in `pump_with_reports`). The stored document is complete; only another tab of the same document stays behind until the next action. Details: `large-pages/BURST.md`.

## Landed by the Note session

- `large-pages/4-shared-local-burst-is-not-refused.patch`, 2026-12-25 01:43, browser code, its worker test was not run yet.
- Being fixed there: a second tab opens a blank document, and a reload of the first tab then shows that blank one.

## Round two: order and conditions

1. Note reports "linked"; wave 4 and the diagnostic land; build; stage; site; first stage of `run-new.sh`.
2. `land-wave4.py revert-diagnostic`, then tell Note.
3. Note lands its shared set (25 files, contains oversize v2, 1b v2 with a corrected regression, limits). Our own 1b files must not land.
4. `land-wave5.py apply`, schema index and catalogs, build.
5. To measure: 3 photos of 6 MB, reload, time and memory. Note estimates that a history of many small operations stops opening from about 16 MiB on, large operations only near 64 MiB; the warning starts at 12.8 MiB.

## Correction: merge after wave 4

`merge/1` raises the staged chunks to 18 MiB of file, but the reassembled file still becomes one typed command, so merge, replace page, compare, attachments and fonts stay capped at about 390 KB (524,288 bytes of command) until the raw route lands in round two. The notice of `merge/1` names 18 MB and is wrong until then.

## First check on the round two site

Load ONE stored PDF (edit, wait, reload, edit, Save) before any other stage: Note's larger load steps (envelope maintenance ladder) change every document load. Note runs the native archive load tests right after landing, before a wasm build. Stop and tell Note at the first difference.

## After the release

- Labels with newlines or spaces in printed text: writer and reader together (`release-checks`, point 4).
- Preparation phase: time slice with input and Cancel check first, then more than 64 items (`large/STEPS.md`).
- Wake the outbound queue after an acknowledgement, for a second tab after very large edits (`large-pages/BURST.md`).
- Merge above 8 MiB: raise the staged media ceiling in host and guest (`large-edits/RAW-ROUTE.md`).
- Note's stage B of larger decoder steps; shortening of long histories.
- A cancelled operation stays mounted in the guest: the next internal command carries its work on (site-6, 1 MB attachment, Cancel at 20 s, actor died at 47 s with `command wire exceeds its declared maximum`; logs `s6-cancel`). The shell only offers to reopen; the guest must retire the operation.
- Host stock smaller than one release step above the low-water mark; host depth 64 against 4,096 in the policy.
- Signing with certificates, OCR, a font for Arabic.

The shared set of round two is closed since 2026-12-25 02:06; further shared changes belong to the round after it.

## W4-9 A reload ended on a blank document with no message (site-5 on 6268 only; not on 6271)

- Status: not reproduced on the newest state (2 runs, `reopen71b` and `reopen71c`). Open until the new engine confirms it.

- User sees: after a reload, an empty page, no notice, no progress; still so after 180 s.
- Evidence: `T/🗑️generated/confirm` (`none-140-after-reload.png`; the file saved then has no text and no drawings, the one saved before has both). The console's `BOOTDBG choice` named the right stored document. So the pane kept the program's fresh document: the load was dropped, not a different document chosen.
- On 6271 (newer boot state, same engine) the same 140 edits reopen, a further edit goes into the same record, Save works and no stored record shrank (`T/🗑️generated/reopen71b`, `reopen71c`).
- Severity: release blocker if it recurs (a reopen must end in content, progress or a message). Fix: TypeScript; Note's fixes of 01:05 to 01:38 appear to cover it.

## W4-10 Page numbers on a 200-page file kill the document; Save then gives nothing, also after a reload (6271)

- User sees: "Add page numbers" does nothing and no notice appears; Save File produces no download. After a reload the 200 pages show without numbers, and Save still produces no download (240 s).
- Steps: open a 200-page text PDF (16 KB stored), press "Add page numbers".
- Evidence: `T/🗑️generated/wide3` (`journey.json`, `console-wide-edit-en-US.log`: `member.publication: operation output payload extent exhausted`, `plugin.actor-instance-lost — stdio-pdf#2 died with shard 1`, `3:pdf.thumbnails … bytes: 8389562 … max_bytes: 8388608`). The stored records did not change.
- Not established: whether Save of this 200-page file works before any edit; the recheck of the one-edit-with-200-operations reload could not happen, because the edit was never applied.
- Suspected place: the publication payload bound (as W4-7) and the 8 MiB surface limit of the thumbnail strip.
- Severity: blocks publishing. Fix: Rust/framework.

## Release conditions added 2026-12-25, 02:55

- **Documents above 1 MiB reopen after a reload.** The first fix (pages handed over, in the engine built at 02:49) is not enough: the pack needs a paged receiver, which pdf does not declare. Note builds the assembly into one buffer for all apps in the shared set of round two. Test: `reload-large`, 0.99 / 1.19 / 2.96 / 8.08 MB and the small file with a long history.
- **Page numbers on 200 pages** (W4-10) and other edits of many pages work, or are refused with a notice while the document stays usable.
- **A secret does not come back from a second open tab**, neither after redaction nor after Delete.
- **Closing right after an edit warns**, view actions do not.
- **A document with an hour of small edits reopens clearly faster** than 38 s for 140 edits.
