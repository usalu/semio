# 🔎️ Snapshot Lanes And Concurrent Readers (BUILD_OWNER_REGISTRY_INCONSISTENT)

Code root `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. Log: `🗑️generated/gw-component-build26.txt`, service log reference f1c270e5.

## Verdict on the two hypotheses

1. Lane mutated under a live reader: not the cause. `snapshotTakeLaneV1` (`BUILD/📸️snapshot/🟦️.ts`) leases a lane per command (`<lane>.lock`); a held lane yields the next free `<lane>-N` up to `storage.maximumLanes`, `snapshotPruneV1` only removes lanes nobody holds, and a new lane is seeded by a copy-on-write clone (`snapshotSeedV1`), never by writing a held lane. The concurrent `generate` capture therefore used another lane.
2. Owner registry read from the live root during a snapshot read: this is the cause.

## Root cause

`loadBuildGraphV1` wrapped the read in `settleOwnerRegistryV1(root, ...)` with `root` = the live workspace and never passed `options.sourceRoot` (the held snapshot). So while the attempt read the frozen registry of the cut, the follow loop:

- read `📋️build-owners.json` of the LIVE tree (`readBuildOwnerRegistrySourceV1(root,"current")`), which already held the row of `semio-framework-replication-retained-diff` (peer added the crate at 02:16) while the cut lacked it, so "registry moved" was always true;
- ran `reconcileBuildOwnerRegistry(root, {write:true})` on the LIVE registry (a snapshot read writing the live tree), which changed nothing the cut could ever show;
- announced each round with `emitGraphPassNoticeV1({moved: roots.length})`, which is the "1 path(s) changed under the read" line: it counts the named owner roots, not a watched path.

Four rounds later the budget refused. The cause text in the service log says it: "the row of semio-framework-replication-retained-diff exists; the read that failed did not see it". The frozen cut cannot converge, so following was never able to succeed. The earlier `BUILD_MEMBERSHIP_CHANGED` failures have other causes (see `🔎️graph-read-from-snapshot.md`, item 7).

## Fix

- `BUILD/🕸️graph/📥️load/🧭️registry-follow/🟦️.ts`: `settleOwnerRegistryV1` takes `options.sourceRoot`; the pinned registry read uses the snapshot, and a registry fault of a snapshot read is refused at once (`moved:false`, one attempt, no write to any registry) with the live registry's explanation, instead of following or repairing.
- `BUILD/🕸️graph/📥️load/🟦️.ts`: `loadBuildGraphV1` passes `sourceRoot`.
- Live reads (queries, generation host, `SEMIO_SOURCE_SNAPSHOT_MODE=off`) are unchanged and still follow and repair.

## Tests

`BUILD/🕸️graph/📥️load/🧭️registry-follow/🧪️tests/`: `🔣️.json` (3 cases), independent oracle `🐍️.py`, `🟦️.ts` (3 new tests: live registry has a row the cut lacks, neither has it, the cut has it): one attempt, never moved, both registry files byte-identical afterwards. `repo test-file` on that file: 8 pass, 0 fail (5 existing live-repair tests included).

## Is `repo ./📜️script.ts verify build-owners sync` still needed?

No. The live registry already holds the row (`semio-framework-replication-retained-diff`, root `...📦️packages/🦀️rust`, manifest `Cargo.toml`), and the read-only form `repo ./📜️script.ts verify build-owners` printed `[verify build-owners] passed.` Run the failed command again: a new capture contains the row.

## Not done

Lane lease loss when a client dies while the service still reads the lane is not addressed (the lease is reclaimed by the next taker); no evidence it occurred here.
