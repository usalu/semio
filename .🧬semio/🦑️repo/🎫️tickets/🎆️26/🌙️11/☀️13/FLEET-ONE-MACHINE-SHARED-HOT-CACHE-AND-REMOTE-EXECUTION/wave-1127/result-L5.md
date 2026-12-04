# L5 (1201) replica daemon heap + upgradeHostGrantV1 deadline

Stage: /Users/ueli/semio-wave-sp/1201/L5/stage (after stage-H445a0, queue id H445A0c). Overlay /Users/ueli/semio-wave-sp/1201/L5/ov, scripts mkov.py there.

## (1) Replica daemon heap, measured without restart
| Fact | Value |
|---|---|
| daemon pid 8343 (bun, `supervisor --boot-child run`) | `footprint` 1274 MB at 12:23 min, 1278 MB at 12:35 min: flat after boot (0.3 MB/min), not a steady leak |
| `vmmap -summary` | one JSC/mimalloc region cluster "App-Specific Tag 1": 3.4 G virtual, 1.7 G dirty, 0.46 G swapped; JIT 5 MB; everything else small |
| tracked files / dirs | 324 862 files, 134 724 directories (git ls-files) |
Reading the code: the persistent tables are already compact (typed columns, about 71 B per path per table, paths as UTF-8 pages), and every module-level cache has a cap (noted, viewDirt 4000, homes 4096, verifiedBlobs 100k, relayAudited 64, auxiliaryChecked 4096). So the live set is about 150 MB; the 1.2 GB is a boot high-water mark that the engine does not give back. Biggest transient found: `settleClashes` builds, for the whole queue (a fresh join queues every path), `keys` + `byKey` + `below`, where `below` pushed every id into one list per ancestor directory (about 8 levels x 325k ids = 2.6 M list entries, 135k+ arrays up to 100k+ long, plus one slice string per ancestor that retains its parent string).
Tried and dropped: a compact directory counter instead of the `foldedDirectories` Map (synthetic test: no saving, 10.5 MB vs 6.4 MB, because slices share their parent buffer); removed from the stage, live was never left changed (I briefly touched two live files and restored them byte-exact, `git diff` empty).
Stage change: `below` is gone; entries below a path are found by a binary prefix search over the enrolled ids sorted by key (the technique the same function already used for `scans`), returned in enrol order so winner choice is unchanged. Memory: one Int32 per id instead of an id in every ancestor list.
Honest limit: I could not attach to the live 1.2 GB heap, so the share of this transient in it is unproven; the next restart's footprint after boot is the proof (expect a clearly lower flat line); if still high, next suspects are `loadCheckpoint` JSON/memo parse and the `ordered` array of 325k objects in the clash scan.

## (2) upgradeHostGrantV1 deadline
H445's boundedWait (A1) is not live, so a local bound: `Protocol.upgradeDeadlineMilliseconds` (schema, 1 800 000) overridable by `deadlineMilliseconds` in the context; at the deadline the loop writes one typed `upgradeExpired` line (en/de: operation, limit, seconds waited, waiters ahead, reserved MB) and returns `withdrawn` (the run keeps its grant; the gate's timers ask again, queue position kept via arrivedAt). Files: host-capacity 🔼️upgrade, 🧬️schema, 📏️decision (name union). A1 can later swap the local check for its bounded wait.

## Tests (overlay, bun 1.4.2, nice 10, one process each)
- new `🧪️tests/⏳️deadline`: injected clock, fakes, en + de: pass.
- upgrade agents test: 12 pass. tsc over upgrade, deadline test, replica 🟦️.ts: only error is the missing `hostGrantQueueLineV1` export of live gate (A0 dependency, ships with H445A0).
- replica 🧪️tests/🟦️.ts on staged code: 70 pass, 1 beforeEach hook timeout (same on live code).
