# Canonical row pruning through the deferred XLSX worksheet merge

The staged prune action checks a completed original-row merge against the exact row schedule, consumed backlog, private copy and continuity proof. It makes the canonical decision only after all of the row's planned cell edits settle. It verifies the original row's qualified name and canonical row-number spelling one byte at a time. An empty row with style attributes stays in place. A row immediately before an implicit original successor also stays in place so the successor keeps its original coordinate.

An approved removal queues a typed original row index without moving the private row. The same final sheetData merge applies that removal and any authored new rows, preserving foreign siblings and original indices during the preceding row edits. The prune owner releases its fixed metadata after it enqueues the removal, retains the row, or cancels.

## Verification

Run `20261213T143033969Z-70118-4d6jfe` passed eight composed tests. The three new cases cover removing a canonical empty row with an explicit successor, retaining an empty row ahead of an implicit successor, and retaining a styled empty row. All three insert a new row and preserve intervening foreign XML. openpyxl independently reopened each exact emitted worksheet. It confirmed the new A6 value, the original successor's A8 or A5 value, and the retained row style in the styled case. The tests mount the actual worksheet cursor, staged row and sheetData merge, and native allocation and extraction method bodies. Framework effects, paged-list and retirement control are modeled.

## Remaining integration

This safety proof assumes the row-major schedule represented by the staged batch. If a separate caller supplies arbitrary mutation order, the cold reducer's sequential successor can differ from the original successor recorded by this plan. The registered transition needs to settle how that order is authored, validated and replayed before enabling the retained path. Shared-formula dependent materialization and the complete styled and scalar author paths remain open, along with native Store linkage and end-to-end paste, cancellation, undo and archive acceptance.

[Composed reproducer](🗑️generated/store-row-prune-apply/verify.py) · [Continuity repair](store-array-continuity-repair-dec13.md)
