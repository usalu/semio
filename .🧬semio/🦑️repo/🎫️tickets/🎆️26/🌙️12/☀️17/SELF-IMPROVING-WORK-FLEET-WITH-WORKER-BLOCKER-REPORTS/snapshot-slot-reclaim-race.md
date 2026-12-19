# Snapshot Slot Reclaim Race

Blocker: g1-server-908. Fault: `repo dependencies ensure` (run 20261218T124937543Z-78846-vh9qtz) failed after 15 min with `ENOENT lstat ~/.l/3f08/s/repo-3/.../workspaces/policy.json`.

## Findings

- Slots are lanes below `<overlay>/s` (`repo`, `repo-2`, ... `main`). Protection of a lane was only its `<lane>.lock` lease (owner pid and start time). `snapshotPruneV1` (age, surplus above `maximumLanes` = 6, disk and inode pressure), `snapshotPruneOrphansV1`, `snapshotRetireBaseV1` and the disk-recovery private-overlay port all decide "idle" from that lease alone.
- A command reads project source from the lane through the receipt in its environment (`snapshotPlanRootsV1`), in whatever process runs the graph read: the lease holder is the launcher, not necessarily the reader. A lease that is released, handed over or judged free while a long command (15 min here) still reads makes the lane look idle and the surplus rule retires it. The retirement removes the lane and all sibling files in one step, which matches the vanished slot (no `.lock`, `.lane.json`, `.receipt.json` left).
- The only reader registry (`main.readers`) covers the persistent base only and voids registrations after `readerMaximumSeconds` (1800 s), and never protects numbered lanes.

## Fix

- New `📸️snapshot/👁️lane-readers`: per-lane reader registrations (`<base>/.lane-readers/<lane>/<pid>-<rand>`, pid plus start time, alive exactly as long as the process, no age limit) and a retire protocol: marker first, reader check second; readers register first, marker check second, so either the retirement sees the reader or the reader sees the retirement and is refused (`snapshot.lane-retiring`, EN and DE).
- `snapshotPlanRootsV1` registers the reading process for its lane once per process.
- Both prune implementations (`🪨️lane-store`, `🧹️lanes`), `snapshotRetireBaseV1`, `snapshotPruneOrphansV1` and the private-overlay owner port honour readers.
- Policy: `storage.readersDirectory`, `storage.retiringMarker` (schema updated).

## Tests

`📸️snapshot/👁️lane-readers/🧪️tests/🟦️.ts` with `vectors.json` (schema-validated by Ajv): live child reader keeps an unleased 30 h old lane through both prune implementations, retired after the reader ends; refusal protocol; void dead registrations; concurrent readers against retirement for 12 rounds with 24 readers each, asserting no lane is removed while a registered reader holds it.
