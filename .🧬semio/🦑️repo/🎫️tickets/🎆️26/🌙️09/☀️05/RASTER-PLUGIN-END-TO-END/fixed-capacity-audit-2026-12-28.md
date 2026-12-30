# Fixed capacities a normal image document can exceed (2026-12-28)

Read from the source of `~/.l/raster/check`. Nothing here was run. "Visible" means a localized notice exists for the refusal.

## Too small and fixed (check, live, second; not compiled)

| Limit | Was → now | How to hit it | What happened |
|---|---|---|---|
| Layer stack allocation | 4 KiB → 1 MiB | add about 5 layers to one stack | publication rejected, raw code |
| Document record bytes (`RASTER_MAXIMUM_NESTED_BYTES`) | 256 KiB → 64 MiB | a few hundred layers, or about 16 adjustment layers (16 KiB parameter page each) | publication rejected, raw code |
| Lasso outline points (command, pixel kernel, schema, TS) | 4096 → 32768 | a long freehand drag | "outline could not be read", not localized; now its own notice |

## Too small and NOT fixed (not safe without a compile and test run)

| Limit | Value | How to hit it | What happens | What it needs |
|---|---|---|---|---|
| Images per document (`RASTER_OWNED_MAP_CAPACITY`) | 64 | 64 layers with own pixels, or layers plus masks; 500 layers cannot all have pixels | refused; visible ("already holds 64 images") for apply, mask, flatten; a brush stroke gives `raster-store.stroke-original-capacity`, raw code | split the asset map's capacity from the parameter map's (they share one constant); index is `u8`, work units and binary-mutation laws derive from it |
| Text layer (`MAX_TEXT_BYTES`, `TEXT_LIMIT_BYTES`) | 4096 bytes | 10,000 characters of text | visible | text is one owned field, bounded by the 4 KiB field page in census, clone and codec: needs paged text |
| Document envelope decode (`ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES`, framework) | 256 KiB | reopening a document whose structured part (not its images) is larger: several hundred layers | not traced | owner of the store; verify with a 500-layer save and reopen |

## Large enough, or bounded on purpose

| Limit | Value | Judgement |
|---|---|---|
| Group nesting depth | 32 | above 10 |
| Children ungrouped at once | 1365 | above 500 |
| Guides | 256 | enough; visible |
| Layer name | no limit of its own, 4096-byte field | above 255 characters |
| Gradient stops | 16 | enough; "add" is hidden at the limit |
| Curve points | 16 | enough; "add" is hidden at the limit |
| Polygon shape sides / points | 64 / 1024 | enough |
| Brush stroke | split into parts, 131072 points | enough; visible |
| Brush presets / preset name | 24 / 40 bytes | small but harmless |
| Recent colours | 8 | by design |
| History list items (framework) | 100,000 | above 1,000 steps |
| Document archive members (framework) | 1024 | above 500 |
| One edit (framework) | 64 MiB | enough for structure |
| Image side / pixels per import | 16384 / 16,777,216 | visible; larger photos are scaled down |
| Import file | 16 MiB | visible; a large camera PNG can exceed it |
| Clipboard system PNG (`CLIPBOARD_PNG_MAX_BYTES`) | about 1.2 MiB of PNG | copying a large selection; behaviour above it not traced | open |
| Selection radius / stroke width | 256 | enough |
| Zoom | 32× | enough |
| Image bytes per document | derived from the grant | handled by a5124e75a1a686cb5 |

## Refusals that are still not localized
Store preflight codes (`raster-store.*`) reach the user as `interactive-job.publication-rejected` with the raw code as message. The other `raster-selection-*` strings are raised as plain messages although notices `raster.selection.*` exist.

## Readers of a saved document, against the writer (traced by reading; not run)

| Route | Reader | Its limits | Writer's limit | Verdict |
|---|---|---|---|---|
| Page reload, New/Open of a saved document, folder reopen, project archive import | document archive load: parent Pack through the paged snapshot receiver; parent history | Pack ≤ 128 MiB (`DOCUMENT_ARCHIVE_MAXIMUM_BYTES`), depth 64, 1,000,000 symbols, 64,000,000 items; history ≤ 128 MiB, text 1 MiB, 65,536 fields | records ≤ 1/8 of the archive (16 MiB), stack ≤ 1 MiB | reader is larger |
| Rows of the decoded document → store | snapshot clone authorities | the same census constants as the writer | same definition | equal |
| Images and other members | member admission; member extent | member ≤ 4 MiB, ≤ 1,024 members, release ≤ 256 KiB per registry page | image budget (`admit_archive`) | a5124e75a1a686cb5 keeps assets ≤ 1,024 |
| Checkpoint restore, history replay, undo past a checkpoint | same store authorities; history decode | as above | as above | equal; one-item grant fixed earlier |
| Open of an exported raster `.json` | file import | 16 MiB file; rows per import 512 → 4,096 | editor writes more than 512 rows | raised |
| Envelope decode (256 KiB) | `ArtifactEnvelopeDecodeAuthority` | 256 KiB | — | no production caller found (tests and composer API only) |
| `hydration_fold_byte_grant` (256 KiB) | — | — | — | used by its tests only |
| Clipboard | paste of a system PNG | 1.2 MB PNG; selection 16,384 px side | — | refusals already localized |

Open: history is part of the 128 MiB and only image edits are counted against it before a save; a very long session of non-image edits is not guarded.

Writer now: `RASTER_MAXIMUM_NESTED_BYTES = DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 8`. A rejected publication now shows its sentence (`interactive-job.publication-rejected` is a carrier code; `raster.store.*` notices en/de).
Proof still owed: laws `a_large_document_is_saved_and_reopens_as_itself` and `a_stack_past_its_bound_is_refused_and_the_saved_document_stays` (`🔁️import-rebase`). Relink 5 is not to be published before the first passes.

Correction (a5124e75a1a686cb5): raster images are stored inline in the raster record, not as archive members, so the 4 MiB member bound does not apply to them; they sit in the parent Pack under the 128 MiB bound and the image budget. In `second` the asset map now holds 1,024 and text fields 61,440 bytes.

## Archive budget at publication (relink 5; rustfmt-parsed, not compiled)
- `admit_document_archive_growth` (spr archive schema), called where a plugin command publishes artifact mutations (`typed-operation-unit`): running total = archive last loaded or copied + 2 × (encoded operation + header) of each syncable operation; images stay counted by `admit_archive`.
- Reserve 1/8 (16 MiB); edits up to 4 KiB of history may use half of it. Undo, redo and export are never checked. Refusal `document.archive-full` (en/de). The percentage feeds `history_full_percent`, so the host warns from 80 % with its history wording.
- Not covered: publications with child emits, peers' remote edits, live history-lane commands. The total is an estimate between loads and copies.
- History folding: not used; nothing drops undo steps.
- Members: the raster emits no child documents and stores images inline, so the 1,024 archive members do not limit images plus masks; the asset map does (1,024 in `second`, 64 elsewhere). 500 layers with masks (≤ 1,000) fit in `second`.

## The hard limit (settled from code for relink 5)
- Undo and redo do append to the history.
- Every whole-document save and hand-out in the shell passes `encodeSavableArchiveV1` / `archiveExcessV1` (`🛠️ShellHelpers/💾️saved-state/📏️document-size`): it measures the actual archive with the reader's sum (parent pack + history + members) against 128 MiB, so it holds for any write that led there. Too large: nothing is written, the stored document stays, the status reads unsaved with a sized notice (en/de) and an export action. From 75 % a size warning (en/de) shows in 5 % steps.
- The publication-time total in the program is an early refusal only. It is NOT a lower bound of the reader's count (a new document's first Pack is not in it; a deletion's inverse can exceed the estimate), so no law asserts that. Its history-view percentage was removed again in favour of the shell's exact warning.
- Law added to `🧪️tests/💾️saved-state/📏️document-size.ts` (passed in live, vitest, selected with the step-warning and member laws): later writes past the limit are not saved, the saved bytes stay and reopen. Three other laws of that file fail or time out under a plain vitest config (the file is listed as not run since 26 Dec).

## Follow-up for the release after: "Free up space"
- `compacted_history` (spr) keeps every edit and drops superseded head records only. Only the native sync folder calls it (`🧹️compaction`). It loses no undo step, so the shell can run it before refusing a save, without asking. How much it frees in a browser archive is not measured.
- Beyond that, space is freed only by giving up undo steps: command "Free up space" (de "Speicherplatz freigeben"), offered in the too-large notice and the 80 % warning.
  1. Count: build the candidate (current document as the new start, the newest N steps kept) and measure it with `archiveExcessV1`.
  2. Ask: "This gives up {count} undo steps and frees {size}. The document itself stays as it is. Export a copy with the full history first?" Choices: export copy, free, cancel (default).
  3. Apply as one explicit history operation, never automatically; refused while peers share the document; the event is recorded in the new history.
  - Open: no operation that moves the start of the history exists as far as read; it belongs to the store and needs its own laws (current document equal before and after, kept steps undo identically, cancel changes nothing).

## "Free up space", store operation (`second` only; rustfmt-parsed, not compiled)
- `store::os_store::free_space::freed_space` (`🏪️store/🧹️free-space`): the current document as a new start; answers undo steps given up, bytes freed, the replacement files and the question in en/de. `FreeSpaceChoice` defaults to `Cancel`. It applies nothing: the caller loads `files` as one document replacement.
- It gives up all undo steps; keeping the newest N is not built.
- Law `freeing_space_interrupted_at_any_turn_leaves_the_old_or_the_new_document` (`🔁️import-rebase`).
- Not built: the command, the dialog with the full-export offer, and the entry from the too-large notice and the 80 % warning.
