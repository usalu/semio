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

## Untouched rule (28 December: content, not times alone)

`stageStandingV1` (12 vectors, python oracle) against the live file of the same path: no such file or another size = `foreign`; same size and modification time (under 2 ms) and `ctime <= last refresh + 2 s` = `untouched`, not read; everything else = `compare`. A time that cannot be read is never `untouched`. Last refresh: `at` of the sync record, without one the time of the overlay marker, without both every file is read. A file that is read is safe only when its bytes equal the live file, the stage folder's `tree/<path>`, or a git blob (`foreign`: the last two only); all others are rescued.

Cost, per overlay (policy): `compareFilesMax` 20000, `compareBytesMax` 1 GiB, `compareMillisecondsMax` 120 s from the first read (also cuts `git cat-file`). A bound reached = the overlay stays, journal `refused` / `comparison`. It is then not compared again for `compareRetryMilliseconds` (24 h), or until its last refresh changes: journal `refused` / `comparison-deferred`, `compared` 0, with `until` and `note` (en, de). The memory is `~/.l/.r/<base>.<overlay>.uncompared.json`; lost, damaged or from the future = one more comparison; it can only keep, never remove. Every journal row has `compared` (files read, `null` when nothing was compared). Two `lstat` per file of the overlay; before, an untouched file cost one.

Still counts as untouched: a file laid in **before** the last refresh with exactly the size and modification time of the live file (the sync itself calls that the same file).

Stricter than asked: an equal-size file whose modification time differs from live is read even when its `ctime` is older than the refresh (so `cp -p` over a file before a later refresh is saved). The price: a file live changed since without changing its size is read, and rescued when its old content was never committed.

## Consequences

- An orphaned base (checkout gone) cannot be compared: its overlays do not fit the rescue budget and stay.
- The bound counts `.real` folders among the "2 newest", unchanged.

## State, 28 December

- **Rebased** onto live after `image-room-and-unknown-stays-stage`. Four files had moved: ledger `policy.json`, ledger `🟦️.ts`, cache-gc command (merged without conflict; live's and the stage's changed lines are each carried exactly), stage-sweep test (replaced by the stage, live's `{}` line kept). `stage.json`: bases = live of this time, `after` empty. `taken-back.py`: 0 questions.
- Live: `cacheHomeDirectoryV1` added and `cacheRootDirectoryV1` takes an environment (the stage now uses the former wherever it used `homedir()`), `nxToolingReclaim` exported and answers busy, `giveImageSpaceBack` in the command, ledger areas `checkout-records` and `ticket-build-leases`, native root 9579790336 bytes (the stage changes no root size), stray reason text.
- `our-stage-folders-still-go-stage`: nothing to take over, its law landed with the image-room stage in a larger form; it is green with this stage.
- The gap is closed as described under "Untouched rule"; the pinning test is turned round (before and after the last refresh: `cp -p` over a file and new, unpacked archive, hard link; renamed folder; same size and time; bounds; no record).
- **Tests, all inside the sandbox** (`trial-59-41/box.sh`, box `sweep2`; write to the real `~/.l` refused, `~` is the box's home): stage **42 of 42** (stage-sweep 36, idle 1, orphans 4, stages 1). Banned outside the box: `🪣️stage-sweep/🧪️tests/🟦️.ts`, `🧹️cache-gc/🧪️tests/🟦️.ts`. Nothing ran outside.
- Neighbours, with the stage and on pure live, identical: disk-recovery 33/1 (run records and ticket output), pressure-adoption 3/4, `🧭️callers` 2/1 (only because the mirror has no `.git`; its `git grep` finds nothing on live), ledger 18/0, test-home 10/0, our-stage-folders 1/0, host-pressure 1/0, cache-gc 34/0, unknown-stays 1/0, empty-folders 8/0.
- Red on live too: stage-sweep "the host root is the directory under ~/.l" still expects `collect.stages` and `.checkout` in the area `source-snapshots`, which `checkout-records` replaced; the stage drops those two expectations.
- Type check (`type-check-stage.ts`): **0 new**, 43 old, 0 moved. Two of the old ones are in changed files and on live too: disk-recovery `🔌️real/🟦️.ts:262` (retired overlay volume) and `🧹️orphans/🟦️.ts:60` (`fs-extra` without types); the script exits 1 for them.
- Not run: give-back and busy-image tests (they need disk images, which the box denies). Not measured: what the comparison costs on a real overlay.
- An overlay that hits a bound costs up to the bound once a day.
- Lands after nothing else; then `overlay-speed-2-stage`, `slot-retire-stage`.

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

## Afterwards: `overlays` in the clean-up by pressure (asked by worker-readiness, 28 December, 06:00)

A worker below its disk floor cleans only the class `cache-images` by itself (`pressure.classes` in `🧺️fleet-collect/🧬️schema/🔣️.json`). Dry runs: 2.6 GB of old overlays on g1-m10, 2.6 on g1-m18, 0 on g1-m20.

**Yes, when all of this holds:**
1. `overlay-collector-stage` is live AND the worker runs its text (not only: the hub has it).
2. Two ordinary collections on that worker have run with it, and their rows show what was compared, saved and kept; read once by a person or session.
3. What was saved (`stage-rescue`) has a place that is not cleaned under pressure itself.
4. First g1-m10 and g1-m18, one day; then all.

Not before: the present rules would then run more often just where unsaved folders lie. The gain is small (about 2.6 GB each), so nothing is lost by waiting.

## State, 28 December, evening

- Rebased twice: at 19:51 (cache-gc command, live had lost the give-back calls to a stale copy; the loss was taken back on live by 21:06) and at 21:42 after `store-never-compacted-by-recovery-stage` (disk-recovery real and command, no conflict). Live to stage differs by the stage's own hunks only. The proofs above are unchanged.
- Box run after the second rebase (bun 1.4.2 from `.cache/b/t/m/bun`; the box's `~/.bun` one is refused now): stage 42/42; disk-recovery 33/1, pressure-adoption 3/4, callers 2/1, all others green. No path of the stage reaches the shared store.
- Box copy with the store denied: `🗑️generated/disk-collectors/box-copy`. `trial-mirror.py` runs before the box lock: never queue two box runs that may overlap.
- Next: `store-shrinks-below-the-floor-stage` changes `casRecoveryCollectionV1`; rebase with `stage-rebase.py` after it.
- Also: `command-lines-back` obsolete; `clean-up-says-what-it-won`, `clean-up-counts-everything`, `give-back-meagre`, `lane-hold-unreadable` useful; `collect-source-snapshots-stage` (class `source-snapshots`, by name only) on top of them.

## 29 December, 04:00

- `overlay-collector-stage` is live (02:45:47; hub tools 02:53:42). Frozen text: 42/42 in the box, checksum 91887854db98 before and after. Type check 0 new, 40 old. Plan B (`overlay-keep.sh`) and a second copy pass are no longer needed.
- Hand edits: `overlay-hand-edits.md`.
- `command-lines-back` obsolete. `clean-up-says-what-it-won` and `give-back-meagre` handed to remote-cache-exec.
- Written, waiting: `clean-up-counts-everything-stage`, `lane-hold-unreadable-stage`, `collect-source-snapshots-stage` (no test run yet, no type check of the last two states), `collect-overlays-by-the-land-rule-stage` (tests 3, 36, 5 green; rebase after the 06:30 landing, then type check).
- Next: after 08:28, at 09:00, read `~/.l/.r/removals.jsonl` against the 38 overlays (`overlay-reading-2026-12-28.txt` lists them).
- `disk-recovery/🧪️tests` in the box: one red, the sandbox refuses `ps`. `pressure-adoption`: outdated test on live, four cases.

## Can hand work lie in a pool or warm slot? (29 December, 04:11)

- Who hands them out (read): `withStageOverlayV1` with `stagePoolTakeV1` (`pool-N`, for `repo stage test|typecheck|lock|cargo`) and `landAwaitOverlaySlotV1` (`warm-N`, landings). Each take brings the slot to live plus the stage.
- Nothing stops a person or agent from editing there; the run prints the path. No code meant for hand work was found (inferred: they are scratch).
- Shown for a pool slot (invented checkout, live's `stageTestV1`): an edit and a new file made in the slot are both gone after the next run that takes it. So the clean-up after 3 days is not the first thing that destroys such work; the next run is. Warm slots: the same refresh by code (read, not run).
- A law that protects such work therefore belongs to the take (rescue what a take reverts), not only to the clean-up. Not written.
- `collect-overlays-by-the-land-rule-stage`, law against live's collector (`collect-overlays-RED-CHECK-stage`, never land): 3 red (7-hour hand edit; old overlays, which also lose the 7- and 71-hour ones; locked base), 2 green (preview, texts). With the stage: 5 of 5.

## 29 December, 08:10

- `collect-overlays-by-the-land-rule-stage` ready since 06:07 (law 5/5, fleet-collect 36/36, class-set 5/5, red against live's code).
- `clean-up-counts-everything-stage` (on the first): 6, 12, 6, 36, 1, 2 green. `lane-hold-unreadable-stage`: 13, 3, 12, 4 green. `collect-source-snapshots-stage` (on the first two): law 7/7, red with live's retentions (2 of 7), neighbours green.
- Type check of all four: 0 new, 62 old, exit 0 (`type-small.log`, 07:30).
- Tests with `🗑️generated/disk-collectors/rest.py`: a linked mirror imports live text through unchanged modules, so it copies the whole folders under test; a text test must assert that the key is not in the answer (an unknown key answers `fleet-collect.<key>`).
- Open: 09:00 reading of `removals.jsonl` against the 38 overlays.
