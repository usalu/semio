# ✂️ Early cutoff (patch `early-cutoff-1224-ccx.patch`, base `~/.frz/ccx`, not for the next build)

Nothing was compiled or run. `patch -p1 --binary -E -F0 --dry-run` is clean; a Python model of the driver reproduces the fixture counts, whole and in slices of one compute.

## How it works
- `InferredField::unchanged(kept, computed)` is new, default `false` (today's behaviour). Only `ModelGraph` and the test field `ClampSum` opt in.
- A link now has `hash` (dependency hash last checked) and `output` (the hash that last moved the value). Children chain `output`. A cut keeps value and `output`, records no change and marks nothing moved, so children are carried.
- No value digest: the value behind an `output` is fixed by it, so nothing is serialised or hashed. A cache entry under a cut node's hash shares the kept value.
- Cost: one `==` per recomputed node that had a value, at most one walk of the value just computed, stops at the first difference, allocates nothing. `ComponentEntry` with the same family `Arc` compares only its own value.
- Slicing, cancellation, progress: unchanged; the compare sits in the compute's slice. A cut node still counts as computed. The funded original driver keeps no previous values and is untouched.
- `InferenceSession::root` is now over keys and output digests: it moves when a value moves, and differs from a cold session's root. No non-test caller found.

## Laws
- Framework: schema and fixture `early-cutoff` (edits, undo, confirm; whole and sliced; equal to cold), TypeScript oracle in SQLite.
- BIM (`model-graph` incremental tests): freestanding wall computes Room, no other quantity than its own, no Zone; wall, door, storey and type edits and undo equal cold.

## Limit against the requested law
"No Envelope" holds only without `space_conditions` (IFC test house). With conditions (example house) every `Envelope` of the storey takes the new wall layout and solid as parents, so it is computed again. It should compare equal, so no `EnergyTotals` follows; the law asserts that instead. Cutting the Envelope compute needs a narrower parent list in `plan` (not done).

## Doubts
- Room equality after a disjoint new wall depends on the room boolean returning bit-equal outlines (obstacles are re-indexed). The two BIM laws test it.
- `==` treats `-0.0` and `0.0` as equal; `NaN` counts as moved.
- Existing BIM or editor tests that expect a dependant to be computed behind an equal parent would now see fewer computes.
- `Link` grew by 32 bytes; a retirement test counting session bytes exactly would notice.

## Review (2026-12-24)

Original patch: NO-GO. `Totals` reads `spaces.contains_key` without a declared dependency, so a cut quantity can leave `Totals.missing` stale; `==` also equates -0.0 and 0.0. `early-cutoff-1224-ccx-reviewed.patch` keeps the framework opt-in only (GO by reading) and removes the BIM override and its laws, so it gains nothing for BIM. To opt BIM in: every descendant must declare all it reads (audit `dep_input` and `touched`, start at `Totals`), floats compared bit for bit. It stays beside ccx.

## For ccy (2026-12-24, second reading)

`early-cutoff-1224-ccy-reviewed.patch`: Room and Envelope opt in, bit-exact; GO by reading, nothing compiled. Three faults of the first version fixed (Envelope levels without a building record; two laws that could not fail). Open: bit-equal room outlines after a disjoint wall (else no gain, the freestanding-wall laws fail); no BIM law covers cancellation or the Totals/Schedule/Envelope storey declarations. Audit: `early-cutoff-audit-1224.md`.
