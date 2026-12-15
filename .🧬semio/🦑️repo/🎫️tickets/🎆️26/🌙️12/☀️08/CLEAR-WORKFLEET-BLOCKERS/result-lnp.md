# LNP: lane pool admission waits although the disk is roomy

## Findings (the three questions)
Waiting message: `poolWaiting` of the native lane pool (`🛤️native/🛤️lanes/🦀️.rs`, `make_room`, `plan_room`, `room_verdict`), polled by `acquire_pooled_lane_prepared` (50 ms growing to 1 s, no claim held while waiting).
1. Cap. Not a fixed cap and not the disk: the room was the free bytes of the volume of the lane root (`volume_bytes(root)`), i.e. the compiler image `rust`, plus a fixed 2 GiB (`pool.estimate.freeFloorBytes`). Measured now: image `rust` 44.8 GB free of 77.3 GB, host disk 114.8 GB free above a disk-recovery hard watermark of 16.1 GB (`disk-watermark.json`). A lane needs wanted + owed growth + floor <= image free: 2.8 + 46.8 + 2.1 = 51.7 GB > 44.8 GB, so it waited while the disk had 98 GB above the floor.
2. Still expected to write: worst case per lane. `growth_bytes` = sum over running lanes of the flavour of (wanted - last recorded size). The recorded size (`lane.size`) is only written when a build ends, so a running lane is counted with 0 bytes and owes the whole estimate (95th percentile of finished lanes, at least floor). Nothing is credited while a build writes. About 17 running lanes x 2.75 GB = 46.8 GB.
3. Dead and finished lanes: the Rust pool already drops them: `claim_held` ignores a claim whose holder is dead or silent (`stale`), `lane_live_with` deletes markers of dead processes and counts a live holder only while the lane saw work within `pool.holder.idleMilliseconds` or a descendant runs, `reap_orphan_lanes` runs each poll, a waiting build holds no lane. The TS growth ledger (`readGrowthReservationsV1`) removes rows of dead owners and abandoned rows. The coordinator's kill of about 85 runs at 21:51 therefore released their claims at once: queue 0, 13 grants at 21:52 (`capacity status`), only one reservation file is left (owner pid 45902, alive).

## Measured per-build writes
22 recorded lane sizes of `.cache/b/r/m/u/l` (GiB, sorted): 0, 0, 0, 0, 0.01, 0.01, 0.08, 0.34, 0.42, 0.55, 0.68, 0.87, 0.96, 1.17, 1.19, 1.44, 1.94, 2.04, 2.09, 2.12, 2.53, 2.58: median about 0.9, p95 2.5, which is the 2.8 GB wanted. Crate-set peaks in `lane.peaks` reach 19 GB (full workspace test builds); the estimate takes the p95 of the crate set, so a heavy set learns its own larger final size.

## Done
- `🦀️.rs` (lanes): `owed_bytes(expected, recorded, written)` = expected minus the larger of recorded and live-measured, never below 0; `PoolLane.written_bytes`; `live_lane_bytes` measures running lanes of the flavour live (not recorded, so the release still measures the end state; one walk per lane per `pool.room.liveMeasureMilliseconds`); `HostDisk`, `host_disk_of`, `host_disk_in` (free bytes and hard watermark from the disk warden publication, none when stale); `Need.host_free_bytes`, `Shortage.{floor_bytes,written_bytes,running}`; `Settle.host`, `Acquire.host`; `plan_room` uses the host free bytes and the watermark as floor when known, else the former volume rule.
- Session (`⌨️command/🦀️cargo/🛤️session/🦀️.rs`): `place` passes `host_disk()` (warden publication of the capacity directory).
- Schema first, both twins of the policy (`🧬️schema/🔣️.json` of lanes and of unit-cache): `pool.room` {publicationFile, publicationStaleMilliseconds 30000, liveMeasureMilliseconds 15000}; `poolWaiting` en/de names the exact numbers: need, disk free, floor kept, room, running lanes, written so far, still owed, kept, image, reclaimable.
- TS twin: `laneOwedBytesV1`, `laneHostDiskV1` in `📍️placement/🟦️.ts`.
- Tests with oracle: independent Python oracle `🛤️lanes/🧪️tests/🚦️host-room/🐍️.py` writes `🧫️fixtures/💽️host-room.json` (12 room cases incl. the replay below, owed, host publication vectors; `check` mode); Rust test `the_room_of_the_pool_is_the_free_disk_above_the_recovery_floor...` and `the_wait_names_the_exact_numbers_in_both_languages_and_a_dead_holder_owes_nothing`; TS test `📍️placement/🧪️tests/💽️host-room/🟦️.ts`.
- Replay of the blocker with the measured numbers (17 running lanes, 2.8 GB wanted, image free 44.8 GB, disk free 114.8 GB, floor 16.1 GB): old rule not placed, new rule placed. With a live credit the owed growth falls further (16 lanes at 1 of 3 GiB owe 32 GiB, not 48 GiB). The two waiting builds are therefore admitted by the new rule; they start once the installed repo carries it (INSTALL REQUEST).
- Progress and cancellation in waits unchanged: poll loop checks `cancelled()` first, wait text is reported once, session repeats `laneRefusedWaiting` every 30 s.

## Verified by
- `repo cargo test -p semio-framework-repo-cargo-lanes --lib`: 34 passed, 0 failed, 2 ignored (child-driven), twice after the last edit.
- `repo cargo check -p semio-framework-repo-cli --lib`: exit 0 (session wiring compiles).
- `bun test` placement `💽️host-room` 3/0 x3, `🚦️verdict` 2/0; Python oracle `check` equals the fixture.
- Capacity status at 21:52: queue 0, 13 grants.

## Not done
- Live end-to-end proof on the installed binary: the installed repo embeds the old contract (a reinstall is running), so the new admission only acts after the install.
- Disk-recovery floor is the hard watermark of the publication; no override of it for `pool.estimate.freeFloorBytes` remains except as the fallback without a publication.
- TS pool (`🏊️pool/🟦️.ts`) has no live-written credit; its commitment budget (`hostCommitment`, `nativeImageCommitment`) is a separate admission and was not changed. TS full unit-cache bun suites were started but not awaited.
- The 17-lane figure (46.8 GB) is reconstructed from the code and the measured sizes; the original wait text was not captured.

## INSTALL REQUEST (LNP)
Product files touched: `🛤️native/🛤️lanes/🦀️.rs` and its two policy schemas (lanes, unit-cache), `⌨️command/🦀️cargo/🛤️session/🦀️.rs`, `📍️placement/🟦️.ts`. Next flight (86) should carry the repo binary so the new admission is live; no daemon restart needed.
