# Browser library custody for restored meshes

The browser import of a portable Block archive now hands its restored attachment tree to the normal browser document holder before the archive write. The browser library verifies that the document’s typed reference closure matches the exact staged roster and that each blob is still held by that restore. The write records the resulting attachment hashes with the archive. The transfer releases its temporary holder after the archive has been saved and attached successfully.

This replaces the second per-document holder previously used by the archive importer. Saved exports and duplicates retain the exact tree through the normal library reference index. Purging the last document drops the permanent pins. Restore verification holds at most the visited blob and its links while gathering the roster. Copying verified holds uses bounded batches and conservatively preserves the staging holder if a save fails.

## Evidence

- The standard browser keeper accepted a foreign cached source before the fix. The regression test reproduced the failure in `20261228T150411008Z-36138-p7jwxt`.
- All 44 focused tests passed in `20261228T150639880Z-66568-zsmkb2`. They cover exact source holders, altered rosters, corrupt and cancelled restore, interrupted custody, browser library save and duplicate, archive export and purge, and concurrent binding and retired-owner checks. The browser library and store implementation ran over the in-repository IndexedDB and store doubles. An independent BLAKE3 implementation verifies the mesh tree.
- The scoped diff check passed in the same run. The newer release still awaits the managed Block, renderer and Puzzle producers. Their live handles and verification watchers were observed in `20261228T150045013Z-93403-axm3i0`. No local candidate was promoted.

The reserved mesh picker still needs its own correlated guest publication and release of its temporary holder after the normal saved-document acknowledgement. This restore path does not prove that separate operation. The verified Pages proof remains in the existing local checkout.
