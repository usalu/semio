# 🧱️ Reader limits a writer can exceed

26 December 2026, by reading; nothing compiled or measured. Readers: `DOCUMENT_ARCHIVE_HISTORY_LIMITS` (`🗄️document-archive-load`), the archive's parent and member readers.

| Limit | Value | Writer can exceed it today | Note |
|---|---|---|---|
| operations of one edit (`maximum_fields`) | 128 | **yes** (more than 128 layers in one action) | saved, never opens; fixed by `history-edit-op-limit` (65,536) |
| whole archive | 80 MiB | **yes**: nothing stops the history growing past it; practically far off (below) | `g1-m11-717`; whether the preview says anything was not traced |
| history decode allocation | 160 MiB | **not measured** | decoded structures are larger than their bytes |
| snapshot depth (pack) | 64 | **no for loading** (measured by aa3cfb07400378c9a on the second build: nests of 32 to 100 load; 100 takes about 11 s) | nothing rendered in that bench; canvas and layer list at depth 100 untested |
| genesis memory estimate | 448 MiB | no in the preview (new drawings start empty) | only a large filled genesis (a fresh-history copy, later) |
| text per field | 1 MiB | only by a typed name or a message over 1 MiB | operations are binary |
| transition payload | own maximum | not traced | |
| JSON of operation origin | 1 MiB, 65,536 items, depth 64, 8 MiB | no | Draw writes none that large |
| records | bytes / 11 | no | |
| history steps | 8,192 | no: refused before recording (`history-room`, also in the cut) | |
| members (count; envelope 256 KiB; snapshot 128 KiB) | 1,024 | no (Draw has none) | other programs not checked |
| edits with messages | 8,192 | no while the history bound is 8,192 | |

**80 MiB:** 7,680 ordinary steps are a few MB. It takes about 1,700 imports of 48 KB pictures, or many very large paths.

**Largest edit the program can make:** the layer cap is 1,024 and ungrouping writes at most three operations a layer: about 3,070.

## The edit bound
Readers and writer share `HistoryReadLimits::MAXIMUM_FIELDS = 65,536`; the store's gesture admission takes it as its row bound. The history bound (8,192) refuses first, with a sentence, before anything is recorded. No memory is reserved from the count: the reader admits operations one at a time. `⏯️tool-run` reads its own ledger and is left alone.

## Steps an action costs (from code)
An edit of n operations costs n + 1 of the 8,192 (512 are kept for undo and redo, so about 7,680). Ungroup of 1,000 shapes: 1,002 steps for an untouched group, about 2,000 if the group was moved, about 3,000 if it was also hidden (13 % to 39 % of a drawing's life). Delete 1,000 layers: 1,001. Undo, redo: 1. An action that no longer fits is refused whole with "This document's history is full (…)" although smaller changes still fit: the wording misleads then.
