# Large IFC progress and wall preview evidence, 02:09 UTC

The large IFC acceptance check now selects the named `large.ifc` document-transfer row and retains its exact task ID. It verifies three advancing values of the visible progressbar's determinate `aria-valuenow` in the range 0–100 while that row is still active. The renderer exposes this as the painted progress percentage (`20261230T020228310Z-74758-6mdvzu`), and the actual aj mirror retains the exact selectors and task identity (`20261230T020509875Z-93461-09o2s4`). Missing and indeterminate samples cannot count as movement. A transient estimate correction does not itself fail; only increasing high-water samples count. The check captures the live import frame before keyboard cancellation and places that frame in the visual-review evidence, instead of taking the acceptance screenshot after the import/reload sequence. Earlier semantic cancellation durability checks remain.

The new progress helper was absent in the red fixture `20261230T020332335Z-82011-1uhoyf`. An independent SQLite implementation agrees with the neutral vectors for monotone advances, resets, missing results and malformed or out-of-range values. The fake-page fixture proves that the during-task screenshot is preserved. The final progress, gap, preview, offline and visual suites passed 41 tests and 207 assertions (`20261230T020746226Z-15705-yyquol`). None of these fixtures ran the real 50 MB import in Chromium.

[Wall preview anchor](wall-preview-anchor-0206.md) records the opt-in geometry improvement. It refuses entirely disjoint progress samples and a stale band accompanied only by unrelated guides. It requires a shared fixed endpoint and motion at the opposite endpoint, preserving uncommitted count, one committed wall and undo. The current World export does not distinguish rendering roles for all preview segments. Verify real simultaneous Plan/World mounting and the authored rubber band on the candidate before promoting the check to a required default.

## Ticket source digests

- bim-acceptance-gaps.ts `84f73a2261619be4d71b58ceb1e9394b899be8938d78c67fbb68db399d1ccc6e`
- bim-acceptance-gaps.test.ts `e499248dc3a95233618c20f1870f49b308ed9f96917e3e88054cc309b2740a84`
- cancel-durability.mjs `f73c55c5a33cb1794421d29b6cd0a2ec7ba2b112d67b0ef9aa772773899595da`
- cancel-durability.test.ts `219cf3cae63c33de41427e0be7f2f33f906e5d0f6474458f11c8ccec689b2648`
- cancel-durability.vectors.json `d4bb86d04899af3773629879c5aae65cbb6e529cc4f962c4bf8cb8c1b0648faf`
- bim-wall-preview.ts `b99be85319365bdd8d52978bae296b5aff50a2665118d599b5f7c0d7818c80cc`
- bim-wall-preview.test.ts `15dad699b7c86010600c6f6b6b456292ec79a3e4b828df0cdd4f7ed49c2763d7`
