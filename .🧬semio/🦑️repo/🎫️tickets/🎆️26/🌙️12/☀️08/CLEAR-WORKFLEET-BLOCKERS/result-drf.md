# DRF: attest "silently drifted" test, phantom.txt comes back as delete (14 Dec 2026)

## Finding
- Not caused by the uncommitted replica edits (operations join, merge edit distance, state read counter, marker `markRebaselineAtV1`): none touches drift or the walk. The test passes alone 3/3 on the live tree and 185/0 after the fix; it failed only inside the full file under load (flight 79 plus cargo).
- Root cause is a race in `🔁️replica/🟦️.ts` `publishRoundV1` (candidates of the walk): the test injects `phantom.txt` into `files` (put, absent on disk, no manifest row). If a walk runs before the drift repair (`repairV1` -> `disagreeing` forgets files without manifest row), the walk saw "in state, absent on disk" and published a real `delete` event with a base hash for a path the fleet never had; the `files` row then became a delete row (mtimeMs 0, own hlc).
- Decision: the test is right, the behaviour was wrong. A tombstone for a path whose manifest holds no live put/link is noise in the journal and in every machine's manifest, and also happens for any state row the manifest lost (e.g. after `rebuildFromStore` failure).

## Fix (minimal, fixed forward, no revert of the other lane)
- In the candidate pool of the walk: a candidate whose manifest row is not a `put` or `link` is forgotten from the state instead of published as delete (not counted in `forgotten`, so the register-forgot notice is unchanged).
- Verified: attest TS 185/0 (repo test_file), deletion-guard 9/0, delete-breaker 9/0, durable 8/0, undo 7/0 on rerun (one load flake before), slow/clash files not affected.
- Unrelated pre-existing red: clash D1 (case-only rename) fails with and without this change (verdict `code` field mismatch of g1-m02, 107 s), not mine.

## Rust twin
Not changed, no cargo run (FLIGHT 79 not LANDED). The engine publishes deletes by a different path (`self.files` vs disk in the walk); the same guard (no delete without a live manifest row) should be checked there after LANDED.

## Disclosure
Edit made to a product file while the FREEZE of flight 79 may still have been open (VIEW READY posted 02:13); it is one 3-line change in `🔁️replica/🟦️.ts`.

## INSTALL REQUEST (DRF)
replica `🔁️replica/🟦️.ts` (TS only; native unaffected).
