ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H268/stage-selfcheck AND /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H268/stage-hostname (gate check pending (train)); land stage-hostname AFTER H253/stage (same fleet-status files, use `repo land --rebase`); stage-selfcheck independent. W26 (cache image cap) NOT READY, see section 4.

# H268 (continues A21 status-1129b blockers 3 and 4, W26)

## 1. Tree divergence (m01 m11 m14 m15 m16, m05 lagging): the trees agree, only the git-status view digest differs
Read from the store, no worker touched. For every origin `code`, `manifest` (file content), `head.commit`, `indexTree` and all `guards` are identical; `repo ./📜️script.ts fleet --diff` names ONLY `view.digest` (bucket digest of the `git status` lines at a common checkpoint) for every "diverged" row. The set flips between samples (15:56: m01 m04 m08 m11 m14 m15 m16; 15:57: m01 m02 m04 m06 m08 m11 m13 m14 m15), so it is not a stuck worker.
Causes seen (view.txt of each origin diffed against g1-server):
- 435 tracked files of a removed overlay (ticket `🧰️scripts/H219/tcA/tc-*/blobs`, committed by the auto-commit, then deleted from the tree) show as ` D` on workers (modified 297, deleted 452, untracked 325) while g1-server and m16 still publish a view with deleted 15, untracked 107: their `git status` view is stale (`view.stale: true` on every origin; the server's view was last rewritten with the old counts). Everything else (7 ` M` lines) is edits in flight between two view snapshots.
- Two tracked files exist on the server but are ` D` on m01 m02 m05 m11: root `semio_plugin_instance_dispatch.long-type-*.txt` (stray rustc output committed by the auto-commit) and a nested source copy under a ☀️28 ticket (`stage-grant-record/tree/…`, over the path budget; CLAUDE.md forbids such copies). Guards say `trackedRefused 11, trackedIgnored 1` on every origin.
Cure: none through a request is needed or possible: `repo ./📜️script.ts repair|rebase` only act on the machine they run on (workers have no shell), and the content already agrees. The view digests converge when each daemon finishes its next `git status` (they were rewritten every ~60 s). NOT staged: a verdict rule (judge `diverged` on view.digest only when manifest or head also differ) is a policy change in the attest checkpoint compare; I did not stage it because I could not prove it on a worker. Cleaning the cause: the two tracked strays (long-type txt, ☀️28 nested copy) should be deleted by their owners; overlay/tc dirs inside committed ticket script folders should live in the ticket `🗑️generated` folder (ignored), not beside scripts.

## 2. Duplicate host name `Mac.fritz.box` (m13 m14 m15): not needed to rename, finding downgraded
- `origins/<m13|m14|m15>/addresses.json`: `hostLabel "mac"`, `advertise.enabled=false` (the product already stops advertising a duplicated name), addresses are IPv4 (192.168.178.140/.130/.148); origin id is the machine name (`semio-g1-mNN`). Nothing reads the OS name as identity (fleet-status says "never an identity").
- Renaming needs root (`scutil --set`); `repo fleet hostname apply` asks for sudo on a terminal by design, so a worker cannot do it itself. Not changed.
- stage-hostname (4 files in fleet-status: code, test, python oracle, schema texts en/de): severity `warn` -> `info`, text says it is only a label. NOT run: typecheck, test file, python oracle (no worker slot used).

## 3. Disks (store snapshot 15:57, after the coordinator's 15:20 collect; nothing of mine freed anything)
| origin | tree | free GiB | cache images GiB | largest dir GiB |
|---|---|---|---|---|
| g1-m01 | diverged | 29.9 | 179.6 | r 120 |
| g1-m02 | ok | 26.8 | 180.6 | r 111 |
| g1-m03 | ok | 18.6 | 144.6 | r 83 |
| g1-m04 | ok | 157.3 | 0.0 | root/.🧬semio 45 |
| g1-m05 | lagging | 121.9 | 0.0 | root/.git 8 |
| g1-m06 | ok | 14.9 | 157.6 | r 71 |
| g1-m07 | ok | 17.2 | 171.7 | r 101 |
| g1-m08 | ok | 20.1 | 126.6 | r 81 |
| g1-m10 | ok | 35.1 | 94.6 | d 38 |
| g1-m11 | diverged | 26.2 | 130.6 | r 70 |
| g1-m12 | ok | 68.5 | 121.7 | r 57 |
| g1-m13 | ok | 14.8 | 121.7 | r 61 |
| g1-m14 | diverged | 58.1 | 105.7 | r 51 |
| g1-m15 | diverged | 37.5 | 95.0 | r 73 |
| g1-m16 | diverged | 46.2 | 95.9 | r 110 |
- The 15:20 real `collect` freed 24 KiB in total on m01/m03/m06/m08/m13 (unit-cache, content-store, leaked images, overlays: 0 B): the space is INSIDE fixed-size disk images (`allocatedBytes == declared`), mostly partition `r` (rust targets): m01 120 of 96 GiB cap (sic: content over cap), m03 82/54, m16 110/30, m15 73/32, m07 101/96. Collectors cannot return image space; only smaller image units can (APFS unmap works only up to 2^35 bytes = 32 GiB, per H180's measurement record).
- m13 ENOSPC: the `refused.json` entry is 5 days old (wallMs 11/24) and m13 is ready with 14.8 GiB free; the self-check still dies when /var/folders is full. stage-selfcheck: `dryOpenReplicaV1`/`smokeBootV1` ENOSPC in `mkdtemp` becomes a skipped step named in the report (`skipped:["dry-open",…]`) and the notice `selfcheck.skipped` (en/de) instead of exit 1 that blocks every code update; other errors still fail. Proven: the helper logic only (isolated bun test, 4 expects, pass; copy of the 2 lines, not the staged file). NOT run: typecheck, the staged test `🪫️scratch-full.ts` (imports the command module), suite-table entry for the new test file (train).

## 4. W26 (images at most 32 GiB, owner/age policy, lane-held eviction): NOT restaged
SP/H197/stage-H180 (62 files) sits on two unlanded stages: H122 (55 base files, 25 changed in live since) and H175 (23 base files, all 23 changed). Of H197's own 39 base files 23 changed in live since 01:45. That is about 70 three-way merges across three stacked stages, plus H122's open typing fix, and the proof never ran on any worker. I did not start it within this lane's context; it needs its own lane with a worker slot: order H122 -> H175 -> H180, each `repo land check` in an overlay, then `SP/H197/overlay.sh` proofs. Interim relief that exists today: none through collectors (see 3); host-level relief is H267's.

## Unverified / never ran
Nothing of the two stages ran on a worker. The whole tree analysis is read-only from the store and git status on the coordinator.
