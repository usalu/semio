# Blank page after reopening 140 edits (W4-9)

Read-only. Source read and stored run evidence; nothing was run or edited. `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`.

## Short answer
- **The cause is not yet known.** The evidence does not separate "the load is still running" from "the load was dropped silently". Both paths exist in the code and both look exactly like this.
- **No size limit is shown to be crossed, and the raised caps are not expected to cure it** (inferred).
- **The reload path has no deadline anywhere**, so "blank forever without a message" is possible by construction.

## What the run shows (`🗑️generated/confirm`, `none-140`)
- Stored: 189,660 bytes, history 188,129 bytes, 285 records: 140 edit records of about 1,304 bytes, 142 string records, no transition record.
- After reload: `BOOTDBG choice` = stored, same id. No `BOOTDBG outcome`, no console error, no `folder poll failed`, no notice within 180 s.
- The page is the editor with a new empty document. **Save worked and wrote a blank page** (511 bytes, name `pdf-<time>.pdf`, not `square.pdf`).
- `end-140` gives nothing: it was stopped by SIGTERM at 00:54:26Z. The script version of this run did not sample processor use.

## The path
1. `E/💽️browser-documents/🟦️.tsx:273` starts `awaitStoredDocumentV1`, then attaches the folder. It settles only on `opened`, `failed`, `chosen` or a `folder-unreadable` status (`🥾️boot/🟦️.ts:60-79`). **No timeout.** Proved.
2. The store worker reads the folder and emits `documentArchiveReplaced` (`🏪️store/👷️worker/📁️folder/🟦️.ts:111`). A failed read logs `folder poll failed`; none was logged.
3. `E/🧵️backbone-worker/📬️document-event-messages` calls `readBack.archive`, which loads through `replaceAttachedDocumentV1`.
4. `loadDocumentArchive` drives admit, poll, acknowledge: `app-channel/🧳️archive-transfer/🟦️.ts:72` loops `for (;;)` with a fixed 32 ms pause (`🗃️archive-load-host/🟦️.ts:169`) while the status is pending or running. **No deadline.** Proved.
5. Guest: the maintenance ladder runs DecodeParent, HydrateParent, replacement. A stall becomes a fault only when `completed` stays unchanged for 30 s or 64 polls (`archive-stall-policy/🦀️.rs:22,26`). **A load that moves slowly never faults.** Proved.

## Ways to end without a message
| | Where | Status |
|---|---|---|
| A. Load still running | step 4 and 5 | possible, not shown |
| B. Load skipped as superseded | `E/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts:241` returns without loading when `exact()` is false; the route answers `superseded`; `document-event-messages:182` does `if (outcome !== "held") return;` with neither `opened` nor `failed` | the path is proved; that it was taken is not |
| C. Progress is invisible | `E/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts:315` writes load progress only into the history projection; the History panel was collapsed | proved |
| D. Folder never answers with an archive | step 2 | unlikely: no error, and the stored record is present |

A fault from the guest or a thrown load error is not swallowed on this path: it reaches `detach`, which logs and shows a notice (the 320-edit run shows exactly that).

## What differs at 140 edits
- Per-record limits of the old engine (128 entries): an edit record here has a fixed small size, there is no transition record, and every such refusal is a thrown fault that would have been shown. Records 285 of 8,192; bytes far below the cap.
- What does grow with the edit count is the work to replay the history. Live edits took 435 ms at 25 and 605 ms at 140. If replay costs anything like that per edit, 140 edits plus 32 ms between polls can pass 180 s. This is an estimate, not a measurement.
- I have no reload timing for any count between 1 and 140.

## Smallest test that decides it (no build)
On 6268, reload after **20, 60, 100 and 140** edits. For each, wait up to **15 minutes** and record every 5 s:
1. whether the square is back and after how long,
2. renderer processor use,
3. **with the History panel open**, the load row's `completed` of `total`.

| Observation | Meaning |
|---|---|
| Count rises, document appears late | A: slow load; time against edit count gives the curve |
| Count stops, processor busy, no fault | guest stall the witness does not see |
| No load row, processor idle | B or D: dropped or never started |
| Time jumps between 127 and 129 | a limit after all; then add 127 and 129 |

127 and 129 are only worth running in the last case.

## Watchdog: reopening always ends in content, progress or a message
1. **Visible progress** as soon as the stored document is chosen: a band over the page, "Reopening your document: n of m" / "Dein Dokument wird wieder geöffnet: n von m", with Cancel. Independent of the History panel.
2. **One deadline on no progress**, in `awaitStoredDocumentV1`: the clock already runs every 100 ms. If `completed` has not changed for 30 s: "Reopening takes longer than expected. It is still stored on this device." / "Das Wiederöffnen dauert länger als erwartet. Das Dokument ist weiterhin auf diesem Gerät gespeichert.", with Keep waiting and Try again. A moving count never times out.
3. **Every read-back ends in news.** At `document-event-messages:182`, while boot waits, `superseded` must retry once and otherwise report `failed`; `replaceAttachedDocumentV1` must say that it skipped instead of returning as if done.
4. **No empty stand-in that looks real.** Until the outcome, keep Save and editing disabled with the same band. Today the blank document can be saved and taken for the file.
5. Test with a fake clock: load never answers; answers pending with a constant count; keeps counting; superseded; fault. Each ends in content, a visible count or a message.
