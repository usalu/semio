# 🔒️ Replica Schema Deadlock After the 2026-12-08 Crash

## Symptom

After the 03:22 bugcheck and the 13:01 restart, g1-m05's worktree was missing tens of thousands of tracked files (`git ls-files -d`: 15,902, then 37,022). Every cargo workspace failed on a missing manifest:

- `🌎️hub`: the `semio-s-artifact-stdio-contract-assembly` manifest was missing.
- `✏️s`: the spatial-kernel session component manifest was missing.
- The root workspace: the `durable-group/🚢️commit` manifest was missing.

The `repo` CLI itself was broken by a torn `owned-execution/📥️capture/🟦️.ts` (all NUL). The hardening session restored that file.

## Cause

The fleet entry `run.log` reported the newest segment of **every** peer origin as `corrupt at byte N: Closed fleet event required: must match exactly one oneOf branch`. Those segments are not corrupt:

- Peers run newer shared-worktree code. Their journal events carry a new `kind` field (`"kind":"file"` on puts), and the schema adds a `DeleteFileEvent` branch.
- g1-m05's `📒️journal` schema and reader still had the closed shape without `kind`. Its reader therefore rejected the first newer event of each origin and stopped reading that origin.
- The update that would teach it the new shape sits behind exactly those rejected events. That is a deadlock.
- The tree stayed at a partial fold. Deletions recorded before the cut-off arrived, but newer puts did not.

The local replica state confirmed this. Paths such as the stdio assembly crate are not `put` in the state, so the state is behind the fleet, not torn. `restore-unmaterialised-files.ts`, which restores state-`put` paths missing on disk from store blobs, found only 3 candidates.

## Fix applied (native fallback)

- I took the newest event per path of `🤝️shared-worktree/📒️journal/**` from the newest segments of every origin in `S:/v1/origins/*/segments`. I checked each blob in `S:/v1/blobs` against its sha256 and renamed it over the local file.
- That covers 7 files: `🟦️.ts`, `🧬️schema/🔣️.json`, `🧾️event/🦀️.rs`, and the tests (`🐍️.py`, `💾️store.ts`, `🦀️.rs`, `🧫️fixtures/🔣️.json`).
- The change is additive. The new schema keeps every local definition, including `StorePolicy`, and the reader's imports are unchanged.
- The content is byte-identical to what peers publish, so no stale content enters the fleet.

## Where the deletions came from

- At about 08:05 (hlc 1796713543300–1796713572347), g1-m06 published about 61,000 deletes in 30 s. Its segments 105–119 contain deletes only:
  - `✏️s/🔌️plugins/🗄️stdio` 30,776, `📕️norm` 21,481, `🧱️block` 2,056, `📸️remodel` 1,763, `🖨️raster` 1,039, `🔱️trinity` 1,031, `🗒️note` 895, `🪐️space` 567, `🪵️sourcing` 460;
  - `✏️s/🔨️modules/🏗️fem` 196, and more.
- Segments 120–140 (until about 10:20) re-put about 80,000 files, the deleted ones included. For example, the stdio `🏗️assembly` crate came back at hlc 1796715215237.
- This is a wiped worktree on g1-m06 published as deletes. The delete breaker did not stop it.
- g1-m05, deadlocked by the schema, received the deletes but not the re-puts.
- After the journal update and the service restart at 14:29, g1-m05 applies g1-m06's re-puts without rejections.

## Not done here / lessons

- Do not restore missing files from git HEAD. `.git` is local and a day old. A HEAD restore of `✏️s/🔌️plugins/🗄️stdio` (6,787 files) was briefly written at about 13:45 and removed at about 13:55. None of those files was ever recorded as `put`.
- Structural fix for the fleet owners: a receiver must not deadlock on a newer event shape. Event schema changes need a version bump that old readers skip and report as an upgrade, plus a code-update path that does not depend on reading the events it cannot parse, for example the bootstrap archive or a pinned code channel.
