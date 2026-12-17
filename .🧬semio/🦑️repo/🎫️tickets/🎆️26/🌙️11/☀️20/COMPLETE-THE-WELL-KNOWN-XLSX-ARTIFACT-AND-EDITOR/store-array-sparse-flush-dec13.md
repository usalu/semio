# Store driver for private worksheet row and sheetData merges

The staged driver takes exclusive ownership of one sealed edit backlog and drives its paid merge into an authenticated private worksheet copy. It binds the original row or sheetData, the exact copy, and the original private vector backing. Each action loads an edit, transfers the selected child, acknowledges on a subsequent action, or installs the completed private vector. The driver accepts both a mixed edit stream for an existing row and an insertion stream for sheetData.

A successful or cancelled driver retires queued nodes, discarded merge nodes and backing through their original close paths. It seats the actual native close owner for the Store dispatcher and only releases the outer header after both child headers return and the release action settles. Publication must separately use the exact complete worksheet proof from the containing transaction.

## Verification

Run `20261213T135856532Z-47045-c4zinv` passed nine focused tests. The fixture mounts the staged backlog and merge, native allocation and extraction method bodies, and the exact worksheet copy accessors. It models the Store effects, paged list and retirement dispatcher. SQLite independently reproduced the final private row order. The driver tests include a mixed row with two insertions and one removal, an untouched worksheet sibling, two new rows sharing one sheetData gap, a foreign private copy and a replacement backing at the original slot, and private payload custody across 28 cancellation cut points.

The local disk guard remains active. Its 13:55 UTC sample recorded 1.80 GB free against a 14.50 GB admission floor with managed collection running. No native build or browser run was started in this checkpoint.

## Remaining integration

The containing owner must drive the full row schedule and its final sheetData merge before issuing the worksheet publication proof. Canonical removal also needs an explicit reference when a surviving implicit successor would otherwise move, proof before pruning an empty canonical row, and materialization of affected shared-formula dependents. These semantic actions must finish before publication. The staged flush covers the physical merge and custody. Native Store registration and product acceptance for paste, undo, redo, cancellation, archive reopen and platforms remain open.

[Reproducer](🗑️generated/store-array-sparse-flush/verify.py) · [Edit backlog](store-array-sparse-backlog-dec13.md) · [Forward publication candidate](store-forward-candidate-dec13.md)
