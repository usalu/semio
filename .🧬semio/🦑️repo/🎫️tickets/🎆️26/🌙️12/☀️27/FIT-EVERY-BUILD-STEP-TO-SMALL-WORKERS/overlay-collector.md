# 🪣️ Stage overlays: one removal under the existing collectors (stage `~/.local/share/semio/overlay-collector-stage`, 27 December)

Base: `b7-2-source-stage` (changes none of these files); three files were rebased onto newer live content. Tests and the red check of the orphan prune (`~/.local/share/semio/overlay-collector-red`): instructions in `overlay-collector-tests.sh`.

## Collectors (no fourth one)

| Collector | Rule | Change |
| --- | --- | --- |
| disk-recovery `land-overlays` | older than 3 days beyond the 2 newest entries; all for a checkout that is gone | every `st-…` removal goes through the shared function, whether or not the stage folder exists; finishes trash first; `warm-<n>` unchanged |
| disk emergency `snapshotPruneStagesV1` | until enough is free: trash, overlays without stage folder, with stage folder; never 3 newest or quiet 10 min | shared function; never pool or warm |
| `snapshotPruneOrphansV1` | base without lanes | spares a base whose checkout exists (live already keeps non-empty bases) |

**How often `land-overlays` runs:** nothing runs it on a schedule. The idle collector (`repo cache gc --idle`) returns before the machine bounds. It runs on an unscoped `repo cache gc` without `--within`, and when a disk recovery under pressure reaches that writer.

The separate idle sweep, `mode`, the maximum of 8 and the 24 hours are gone.

## Trash and the cleaner lock

- Trash, exactly: `.gc-<6 hex>` and `trash-(pool|warm)-<n>-<6 hex>` alone or with `.real`, `.sync.json`, `.packages.json`. `pool-<n>` and `warm-<n>` with any side file are never touched.
- The idle collector (`repo cache gc --idle`) now removes trash only: one entry at a time, priority 19 as before, stopping when a request waits at the capacity gate; the next run goes on.
- How often it ran here (run records): 38 runs in 96 h, 33 with collection output, mostly under 80 s, 12 in the last 4 h. Capacity queue sampled 6 times in 90 s: 0 waiting. So no other trigger is proposed.
- One cleaner per base: writer lock `~/.l/.r/<base>.clean.lock`, held by `land-overlays`, the emergency and the idle trash removal, freed by the kernel on exit. No existing lock covered all three (`withSingleCacheGcV1` covers only `repo cache gc`, the idle lease only idle). A later `landRetireOverlaySlotV1` caller takes `stageCleanerLockV1`.
- Orphan prune: live changed meanwhile (4-hex names only, `rmdir` of empty folders), which already spares overlays and held locks; only the existing-checkout guard remains from this stage.

## Shared removal (`stageRemoverV1`, `releaseStageOverlayV1`)

Refuses a live owner session, a mount, a held lock. Under the lock: compare, rescue, journal line written and flushed (`~/.l/.r/removals.jsonl`; failure keeps the overlay), remove marker and manifest, rename to `.gc-<6 hex>`, then delete. Trash needs no prior line.

A file is safe when it equals the live file, the stage folder's `tree/<path>`, or any git blob. Others are copied to `~/.l/.r/<6 hex>/{f,a}` (area `stage-rescue`, 4 GiB, never collected) with `record.json` including counts per reason (`after-sync`, `unproven`, `incomparable`).

## Untouched rule

With a sync record and a known checkout, a file is not read when `ctime <= at + 2 s` and `|ctime - mtime| > 2 s` (`stageUntouchedV1`, 9 vectors, oracle). Without a record, or with the checkout gone, every file is compared.

Slips through: a write that restores an older mtime before a later sync (`cp -p`, `rsync -t`, an unpacked archive), also for a file added that way. I know no cheap catch: size and mtime against live cannot separate it from an older clone, and birth time behaves differently per file system. The test pins this behaviour.

## Consequences

- An orphaned base (checkout gone) cannot be compared: its overlays do not fit the rescue budget and stay.
- The bound counts `.real` folders among the "2 newest", unchanged.

## State of the tests (28 December, 00:15)

- **32 of 32 green** in the proven sandbox (`trial-59-41/box.sh`, box `sweep`, profile unchanged; script `overlay-collector-box-run.sh`): stage-sweep 26, idle 1, orphans 4, stages 1. Before it in the same box: writing to the real `~/.l` refused, `~` is the box's own home.
- Run of 27 December, 09:13: 15 red, see the end of this file; the ten faults of the tests are repaired and green now.
- Not run: type check (queued), the disk-recovery, ledger and pressure-adoption tests of `overlay-collector-tests.sh`.
- **Known gap, pinned by a test:** a file laid into a stage folder with its old time kept (`cp -p`, an unpacked archive) counts as untouched and is not saved. See "Untouched rule".
- Lands only after `cache-gc-unknown-stays-2-stage`, rebased onto it.

## Overlays released by their owners (27 December)

- worker-readiness: `trash-st-agent-ecc3be`, `-ac6129`, `-c73da4` with `.real`, after comparison and rescue. `st-agent-df8a70` (tsx-loader-stage) may go with the regular bound. `st-agent-253a62` released at 08:06, renamed to `trash-st-agent-253a62`.
- fast-landings: `trash-st-agent-6d8b45`, `trash-2-st-agent-6d8b45` with `.real`.
- The other `trash-st-agent-*` of that morning: set aside at the order of the main session by the sessions that started the runs; released by it after comparison.

### Update: the function is staged (27 December, about 08:15)

- `~/.local/share/semio/slot-retire-stage`, on `overlay-speed-2-stage`. Reported by fast-landings: 5 of 5 and 8 of 8 tests in a copy, no type check, not live.
- `landRetireOverlaySlotV1(base, "warm-<n>", confirm, ports?)` returns `{retired:true,path}` or `{retired:false,reason}`; order of the reasons: missing, in-use, queued, last-finished, last-used, declined. The slot used most recently is always kept. A failed rename undoes the earlier ones and throws; nothing is deleted.
- Limits: only one cleaner at a time may call it; taking over the lock of a dead landing is not atomic (true today as well).
- Trash names: `trash-warm-<n>-<6 hex>`, `trash-pool-<n>-<6 hex>`, each alone or with `.real`, `.sync.json`, `.packages.json`.
- Order of landing: `overlay-collector-stage`, then `overlay-speed-2-stage`, then `slot-retire-stage`, then our use of the function.

## Removed dead test, and what stays missing on live

`cache-gc/🧪️tests/🎭️stage-overlays` (9 of 9 red on live) is deleted by the stage; its cases about a held lock, side files and the neighbours of an overlay are in the `land-overlays` test of `🪣️stage-sweep`. Name parsing is covered by the retention tests. Not on live and not added here:

- Byte budgets and pressure ordering of stage overlays (ledger areas `stage-overlays*`, root `~/.lv/o`).
- A `repo cache status` row for stage overlays.
- The disk warden's soft and inode levels do not include them by name.
- `cacheSnapshotHolderV1` does not treat a held stage lock as holding its checkout folder.

## First run (15 red)

- 9 in `stage-sweep`: test fixture. `stage()` aged marker, lock, manifest and folder but not `.real`; the emergency counts the `.real` time as a use (as the cleaner before it did), so every fixture overlay was "quiet". In use, `.real` exists only after an interrupted run and carries that run's time; no collector or probe writes it. Fixed in the fixture.
- 1 in `orphans`: wrong expectation. A closed lock file stays and the base is then not empty, on live and with the stage. Fixed; also the second red of the red check.
- 4 in `pressure-adoption` (not ours): the test passes `pressureBytes` to `runCacheDedupePhaseV1` and `runCasCollectionPhasesV1` (lines 57, 76, 77), live `cache-gc/⌨️command/🟦️.ts` (lines 140, 148) takes no such argument; test lines came with `eb2e735fa3c`. The two "Cannot find module": `🧪️testing/🧩️extracted-function` rewrites only static imports, so the `await import(…🏊️pool/🧩️image…)` inside `runCacheLedgerCommandV1` (command line 193) resolves from the loader's folder; the module exists on live. The stage changes only the `--idle` branch of that file, not these functions.
- 1 in `leases/…/🧭️callers` line 14 (not ours): `git grep` in an overlay without `.git`. The stage changes no `tryLock` call.
