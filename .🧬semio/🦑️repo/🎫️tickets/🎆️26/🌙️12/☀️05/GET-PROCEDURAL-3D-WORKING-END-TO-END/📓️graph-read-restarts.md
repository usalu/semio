# Graph read restarts (journeys run 20261210T115454752Z-96976-d2fi1j)

The run was cancelled after 95 min with SIGTERM. This was a read-only diagnosis.

## Triggers
1. **Heap handover.**
   - The worker's live heap reached 1710 MB, above the 1638 MB threshold, so the read continued in a fresh worker.
   - That worker then waited for a 4.9 GB host grant.
   - This happened 54 times.
2. **The handover cap is not enforced.**
   - `recycles` and `carried` are scoped to each turn: `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs:227`.
   - Every notice therefore reads "handover 1 of 3", and `maximumRecycles=3` never applies.
3. **A terminal failure re-plans the whole command.**
   - The failure is `Internal error: Concrete captured workspace path required … node_modules/vitest/dist/config.js`, followed by `OwnedCommandFailure`.
   - Importer chain: `🔬️test-file/🧪️vitest ← 📸️snapshot/🧊️frozen/📋️used ← 📸️snapshot ← 🌡️host-capacity/🧹️disk-recovery/🔌️real ← 🌡️host-capacity/💽️disk`.
   - The `used` → `vitest` import was added today by the test-file fix lane.

## What it was not
- Live-tree edits: there are no dirty, retry or churn notes.
- A revoked grant.
- A worker crash.

## Convergent design
1. Keep one durable read cursor per read.
2. Carry the recycle counter per read.
3. Size the replacement worker to what the host can grant.
4. Run the post-pass check incrementally against the sealed snapshot.
5. Keep disk-recovery out of the plan's failure path.
6. Give each restart an observable epoch id.
7. Refuse mixed service implementations.
