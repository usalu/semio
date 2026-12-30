# PDF editor: large, protected and damaged files (defects 2, 3, 4, 15), 2026-12-28

## State

| Defect | Root cause | Change | Verified |
| --- | --- | --- | --- |
| 2, dead editor without message | proven | STAGE-LARGE | Bun test red without, green with the change |
| 2, memory exhaustion | not located | none | no |
| 3, AES-256 never opens | not located | none | no |
| 4, 15 MB never opens | not located | none | no |
| 15, truncated file opens silently | proven by reading source | none (design below) | no |

No cargo was run. The current-source build (`rel48`) had not finished, so none of 2, 3, 4 was repeated on current source. No browser was used.

## Defect 2: why a dead editor stays dead and silent (proven)

- A failed guest allocation aborts with a WebAssembly trap. In `🌉️component-bridge-source/🟦️.ts` only refusals tagged `semantic` enter `terminalPollErrors`; a trap has no receipt, so it never does.
- `📨️message-handler/🟦️.ts` therefore answered it without `terminalActor`. The client never retired the actor, `onShardLost` never fired, and `ShellHost` never ran `reopenLostEditorV1`. Every later input was refused (`dispatch-failed`, console only).
- Fix: a `WebAssembly.RuntimeError` from any request of a mounted actor is terminal. The existing path then reopens the editor and shows `ui.common.workerReopened` or `ui.common.workerLost` (en and de already exist).
- Test: `🧪️tests/💥️guest-trap/` with language-neutral `🧫️cases.json`; the engine's own `unreachable` trap is the reference.
- Inferred, not tested in a browser: the reopen succeeds for `big-300.pdf`, and it may run out of memory again. `reopenLostEditorV1` bounds the retries.

## Defect 2: memory (not located)

- Observed on the published build: 340 MB of guest linear memory already after opening a 252 kB, 300-page file, before any navigation.
- Current source already limits canvas paint and thumbnails to the shown window (`canvas_paint_range`, `tree_window_indexed_section`), so the published behaviour may differ.
- Candidates read in source, not measured: the paint cache clones `fonts`, `images` and `objects` of the snapshot; `PagedCanvasMemo` holds a full `snapshot.clone()`; the import encodes the snapshot to a pack while the snapshot is alive.
- Next: on out48 record linear memory after open and after each of 10 page steps; natively count live bytes per phase with the 300-page fixture.

## Defects 3 and 4 (not located)

- 3: current source has a new protected-open envelope (`PdfOpenSecret`) and `Authenticate` phase that the published build may lack. A damaged or password-less file falls to `Phase::ReferenceFile`, which decodes the whole file in one step (`decode_natural_pdf`); that step cannot report progress or be cancelled.
- 4: `15228730` is the fixture's exact size, so all input was consumed and the job stayed in a later stage. The extra unit of the total was not traced.

## Defect 15 (root cause read, not fixed)

- `finish_xref` rebuilds the cross-reference table by scanning (`brute_forced = true`), and `read_pdf_reference` drops that flag; `OpenedPdf` has no field for it.
- `PageTreeCursor` pops a kid that does not resolve (`if !frame.scan(source)`) without recording it, so pages vanish.
- A warning needs the flag to reach the user. PDF publishes its opened document through the genesis completion, which carries no effects, so `Effect::Notify` cannot ride along.
- Recommended: a schema field on the snapshot (opened from a damaged file), set from `brute_forced`, shown as a notice above the pages in en and de. It touches about 40 files (model, pack, text, diff, SQLite, mirrors) and needs cargo.

## Changeset

`STAGE-LARGE/` (`repo stage` layout, helper `stage-large.py`):

- `…/🧵️shard-worker-source/📨️message-handler/🟦️.ts`
- `…/🧪️tests/💥️guest-trap/🟦️.ts` and `🧫️cases.json` (new)
