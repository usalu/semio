# Result OS (orphan state roots, growth reservation, unit pruning)

## Done

### 1. Orphan state-root collection
Found on arrival: a collector `🧹️cache-gc/🧟️orphan-state-roots` (a peer wrote it on 12/09) that only ran inside `repo cache gc` (under pressure or by hand), only looked at `~/Library/Caches/semio/state/<id>` (empty on this host), and had no inventory of links, pointers or leases.
This host held the real orphan elsewhere: `~/.l-H403` (a retired snapshot-lane store, last written 12/08, 47 lanes, lane `H481a` with 3 cache images still attached, no process or holder) and `~/.l-H403-cw1` (empty). `~/.l-trash` is young and was kept.

Changes (schema first, en+de):
- Schema `orphan-state-roots/🧬️schema/🔣️.json`: `bases` (state base and `~/.l-<revision>` stores, each with name pattern and walk depth), `consumers` (link, lease directories, budgets), `intervalMilliseconds` (3600000), trash prefix and rest time, bilingual `texts`. The old single `idPattern` is gone.
- Module `🟦️.ts`: the decision table now has the consumer inventory (rows `consumers-unknown`, `linked`, `pointed`, `leased` after `referenced`): links (symlinks whose target lies in the root, read in `{checkout}`, `{checkout}/.cache`, `{home}`, `{home}/Library/Caches/semio`), pointers (fresh `state-choice/<id>.json` marker), leases (files of the host-capacity claims/grants/parked/queue/asks/unit-waits/cargo-units directories written within the minimum age that name the root), plus the processes (`ps` command lines) and volume holders (`lsof`) that existed. Every row carries its `inventory`. A walk that the entry budget cut short now answers "young" (never judged old from a partial walk). Removal is now rename to `.orphan-<name>-<ts>` (instant, atomic) plus a background delete, so neither the warden nor `cache gc` blocks on millions of files; leftovers are purged by the next sweep after 10 min.
- Warden automation: `DiskWatermarkPortsV1.orphans` (controller) sweeps in enforce mode on the first tick and then once per `intervalMilliseconds`, never twice at once, aborted on stop, lines written bilingually; the real port is wired in `🔌️real`. The `cache gc` command prints the same bilingual lines through `orphanStateRootLineV1`.
- Ran once here: dry run named `.l-H403` (3 images) and `.l-H403-cw1`; the real run detached the 3 images (images attached 19 -> 16), renamed both and the background delete freed inodes (25.74 M -> 24.11 M used) and Data free space 109 -> 118 GiB at the last read (it was still deleting: `rm -rf ~/.orphan-.l-H403-1796871308847`, started by me; the sweep process itself was killed when its background task ended, so I finished with a plain `rm -rf`). A running warden will purge any leftover.

### 2. Host space reservation for lane growth
Existing: `admitLaneGrowthV1` (learned growth from forecast history, +25 % margin) judged free space once, and nothing held it afterwards. (The Rust headroom lease reserves per image for Cargo commands; the lane growth admission did not take part.)
- Policy `unit-cache/🧬️schema/🔣️.json` `growth.reservation` (ledger directory, 10 min linear ramp, 1 h abandonment, claim) with en+de description, new schema definitions `GrowthReservationRow`, `ReservationVector`, new message `laneGrowthReserved` (en/de), refusal text now names the GiB reserved by running lanes.
- `🧹️gc/🔮️growth/🟦️reservation.ts`: pure `outstandingGrowthBytesV1` / `reservedByPeersV1` (same-image peers always; other-image peers only when both growths are host-bound, i.e. the honest measure was capped by the host), and the host-wide ledger under `<host-capacity>/growth-reservations` (atomic rows keyed by image and lane, owner process identity, dead/abandoned rows dropped on read).
- `planLaneGrowthV1` takes `reservedBytes` (short when `growth + floor + reserved > free + drop`); `admitLaneGrowthV1` reads, decides and writes the reservation under the cross-process claim (`commit`), so two racing admissions cannot both get what only one fits; `recordLaneGrowthV1` (already in the `finally` of the compile) releases it. The compiler lane call passes `raw: measureVolumeV1` for the host-bound test.

### 3. Prune unit directories not touched by the current build
Already implemented, no change: `🧹️gc/🪦️lane-units` (`pruneLaneUnitsV1`, policy `laneUnits`) removes build unit directories no build of the last `referenceBuilds` (4) used, when a newer unit of the same crate and kind exists, under the lane and profile locks. Differences from the wording: it runs when the next build enters the lane (the lane is still held at the end of a run), and only when the lane volume is at least `fillPercent` (60) full. I did not add a post-run variant or lower the fill gate; say if you want the gate dropped to 0.

## Verified-by (run, bun 1.3.14 directly; `repo test-file` fails here on a peer's half edit: `rootDevPlaygroundPreparedChildV1` missing, and snapshotting adds the growth being fought)
- `orphan-state-roots/🧪️tests/🟦️.ts`: 8 pass (decision table checked against an independent Python model over 1944 cases, consumer inventory against temp links/markers/leases, store collection with trash purge).
- `disk-watermark/🧪️tests`: 11 pass, including new `🧟️orphans.test.ts` (interval, observe mode, no overlap, failing sweep).
- `unit-cache/🧪️tests/📈️lane-growth/🟦️.ts`: 10 pass (vectors incl. 3 new reservation-aware and 7 reservation vectors against TS, Python and SQLite; reservation lifecycle; race test).
- tsc (strict) on the changed modules: no errors in my files.
- Real run on this host (above).

## Not done / caveats
- `repo test-file` and `repo typecheck` could not be used as gate: a peer's broken edit (`rootDevPlaygroundPreparedChildV1`) and 13 min typecheck queue; the repo typecheck result listed only my already-fixed stale-snapshot test complaint plus `reclaim-contender.ts` (`release` on `() => void`, not mine).
- No Rust twin: neither the orphan collector nor the lane growth admission has one (the Rust headroom lease is a separate per-image rule). Not changed, no cargo run.
- Reservation lives in the TS admission only; fail-open when the ledger claim cannot be taken in 5 s.
- The `.cache/b/n/m/<sha>` native shard images (5 attached, Nov 14-Dec 6) are not state roots and were not touched.
- The still-running `rm -rf ~/.orphan-.l-H403-…` frees the rest when it ends; image blocks held by the large `~/.lv.asif` / `cas.dmg` are not returned by this (see result-disk-df).
