# Framework defects 5, 6, 12, 14 (2026-12-28)

## State

| Defect | State |
| --- | --- |
| 14 drop/Open replaces unsaved work | Fixed in `STAGE-FRAMEWORK`, not landed, not run in a browser |
| 5 photo insert | Not fixed. Hint text is in `STAGE-UI` |
| 6 two quick view clicks crash | Not fixed |
| 12 fast clicks dropped | Not fixed |

No repro was run: no current-source build existed (rel48 failed, out49 pending). No cargo was run.

## Defect 14

Cause (read in source): only New asked (`requestNewDocumentV1` + `NewDocumentQuestion`). Open by picker and file drop both go through `openNaturalFile`, which never asked. So Open by picker had the same fault (source reading, not reproduced).

Change: `requestDocumentReplacementV1({kind:"new"|"open",name})` resolves true at once when nothing is unsaved, else after the answer; a newer request declines the waiting one. `openNaturalFile` asks after a file is picked or dropped, before archive import or natural open, only when the shell is not a multi-app host (that is where the question is mounted). "Save first" saves and declines the replacement, as before. New en/de labels `openBody`, `openProceed`; `NewDocumentQuestion` renamed `DocumentReplacementQuestion`; element ids `framework.document.new.*` unchanged.

Evidence: `repo stage test` of `pinned-chrome` tests: 11 pass. `repo stage typecheck` passed (6 files) before the Rust file was dropped from the stage. New language-neutral rows `replacements` and `replacementTexts`. No third-party cross-check of these rows. The test file had one type error on `unsavedEditsV1(row.entries, ...)`, fixed with a cast.

Unverified: browser behaviour; whether a freshly opened natural file counts as unsaved (would ask on every second open); the multi-file drop sequence.

## view-controls hint

The two changes (hint says drag sets the size; hint row moves to the top while armed) are present in `STAGE-UI`'s copy of `🧭️view-controls/🦀️.rs` (lines 370 and 413), next to its signature hint. The file was removed from `STAGE-FRAMEWORK`. The existing test asserts only the unchanged first sentence; not compiled.

## Defects 6 and 12

Read in source:
- `🫧️transient-and-interaction-stores/🦀️.rs:265-270`: a generation mismatch at advance returns `InvariantViolated`. In `📬️typed-operation-unit/🦀️.rs` the `Transient` and `WindowTransient` arms map it to `OriginalPublicationAdvanceFailure::Primary`, which is returned as the turn's error. Only `Domain` errors that are publication refusals go to `refuse_mounted_publication`.
- PDF view tools publish a whole `SetView` computed from the view captured at job start (`ReaderCommandWork::step`, same shape in `🫧️transient/🧵️work`). Two jobs from one base give one zoom step.
- Current source already serializes ordinary commands (`ordinary_typed_operation_unsettled`, `🖱️inline-interaction-and-latest-wins/🦀️.rs:47,130`). No product command declares `latest_wins_target`, so zoom and fit are ordinary.

Inferred: since the gate's files are older than the published build (27 Dec), either the build did not contain it or the gate has a hole. I did not find the hole.

Next: repro on out49. If it still fails, log transient generation and writer at each bump. Fix direction: a stale transient publication must give the command back to the FIFO and recompute from the new root (the prepared mutation is derived from the old view, so re-publishing it would lose a click); until then it must be a refusal, never a turn error. The same applies to a queued command whose cancellation lease is bound to an older document revision (`bounded one-shot frontier moved past...`), which would drop an input after a document edit (inferred).

## Defect 5

Read in source: a JPEG is split into 32 KiB image rows (`IMAGE_GRAPH_CHUNK_BYTES`) in one edit. The original edit writer bounds the whole edit by `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` = 262,144 (`📤️edit/🧳️custody/🦀️.rs:47`) and each operation by a literal 262144 (`📤️edit/🦀️.rs:68`). The causal decoder bounds payload by the same constant. The file limit offered to the picker is 7,680 KiB (`IMAGE_GRAPH_MAXIMUM_BYTES`).

Inferred: this cap is what `operation output payload extent exhausted` hit (233 kB plus envelope overhead); a 320x200 PNG fits. Not proven: the failing caller was not observed. `cold mutation could not produce its post root` is a second, unexplained failure (`❄️cold-apply/🦀️.rs:240` discards the underlying error; keeping it is the first step).

Next: repro on out49 with `SEMIO_RUNTIME_DIAGNOSTICS=1` (prints `operation output extent at <caller>`). The fix belongs in the replication wire contract: either an edit spans several batches (see `🧩️atomic-group.rs`) or image bytes travel outside the edit by content reference. Raising the constant only moves the limit. The refusal also needs en/de text instead of losing the actor.
