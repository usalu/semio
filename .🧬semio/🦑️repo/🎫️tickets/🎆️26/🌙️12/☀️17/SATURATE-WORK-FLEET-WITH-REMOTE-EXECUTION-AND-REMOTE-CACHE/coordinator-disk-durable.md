# Coordinator disk, durable fix (g1-server, 2026-12-19/20)

## Measured (Data volume `/System/Volumes/Data`, 926 GiB)
- Free at start 69.5 to 73 GiB (reserve 74.1 GiB: cas answered 507), no local APFS snapshots (`tmutil listlocalsnapshots` empty), so nothing to thin.
- What grew since 103 GiB free: the compiler image `.cache/b/r/fixed.dmg` went from about 30 GiB to 63.6 GiB allocated (fully allocated, 64 GiB logical, 60 GiB used inside, 3.4 GiB free inside). Inside it, `u/l/d/b/tmp` held 10.2 GiB: 10 942 `engine-*` scratch directories of Rust integration tests (`CARGO_TARGET_TMPDIR`), left by killed or finished runs (newest 2 h old, none with a live pid), plus the shared test target `d/b/debug` 18.6 GiB and 10 lanes of 0.6 to 10.8 GiB (all with live holders or compilers, untouched).
- Others (physical, `du`): `Library/Containers` 70 GiB (Docker VM, not touched), `.cache/b/d` 16 GiB (dependency generations, live), `.cache/f` 6.4 GiB (runs 2.8 GiB), `~/.cache/semio` 6.7 GiB (cas 3.4 GiB), mounted unit images `.l/3f08/x/p-16c1dec9` 5.5 GiB and `.cache/b/g` 2.6 GiB, shard `pe6920` 1.9 GiB. Source snapshot lanes under `~/.l/3f08/s` are APFS clones (see coordinator-l-root-retention.md): negligible physical.
- Not part of the repo and idle for 10 to 12 days: `~/semio-wave-sp` (70 GiB by `du`, proof slots 1201 to 1208 of Dec 6 to 8, no process, no reference) and `~/.lv` (42 GiB by `du`, an old lane root, no process). Both were real allocation, not clones.

## Reclaimed (only idle, unreferenced; nothing held, no Docker, no user data)
| What | Effect |
| --- | --- |
| `u/l/d/b/tmp/engine-*` older than 90 min, all pids dead (about 5 000 of 10 942 removed by the first pass, the rest by the same command) | image used 60 to 42 GiB inside; host blocks return only as the image trims (dmg 63.6 to 60 GiB) |
| `~/.lv` | idle old lane root removed |
| `~/semio-wave-sp` | stale proof slots removed, about 15 GiB of host free |
| Result | free 69.5 to 73 GiB at start, 111 GiB at the end (`df`: 787 GiB used, 111 GiB free), a 1 MB PUT to the cas stored (`200 Stored`, probe `disk-durable-put-probe.ts`) |

The image still holds about 19 GiB of freed-but-allocated blocks (61 GiB physical, 42 GiB used). They return only through the idle reclaim cycle (`repo cache gc`, detach, attach with UNMAP): not run, because puzzle-wasm and hub-subset-2 cargo lanes hold the mount. Do it in the next quiet window; expect free about 130 GiB.

## Reserve re-evaluation
- Declared before: cache-host `reservePercent` 8, `reserveFloorBytes` 72 GiB (cas schema), giving 74.08 GiB on 926 GiB. The floor was justified by "70 GiB a release build needs free". That is wrong for this host: the compiler image is a fixed, fully allocated 64 GiB image, so a build writes inside it and needs no host free space; and per-lane shards are fixed images of 16 GiB each. Measured growers (image, scratch) are bounded by their own logical size, not by the host reserve.
- Real need: macOS swap (5 GiB of swapfiles now, spikes to 10 GiB), APFS metadata and purgeable headroom, the machine free floor (`hostFreeFloorBytes` 24 GiB, 10 % cap). That is 20 to 30 GiB. A 74 GiB hard reserve on a 926 GiB host made cas refuse 1 MB uploads (507) while 70 GiB were free and the disk was healthy.
- Now (schema-first, `🗄️cas/🧬️schema/🔣️.json`): cache-host `reservePercent` 3 and `reserveFloorBytes` 24 GiB. Law unchanged: reserve = min(half the volume, max(percent, floor bounded by `reserveFloorMaxPercent`, machine host floor)). 926 GiB host: 27.78 GiB (was 74.08). 228 GiB laptop: 24 GiB (was 27.36). The percentage cap is `reservePercent` (and `reserveFloorMaxPercent` 12 for the floor), the absolute need is the floor.
- Ladder, each rung below the next collector: machine reserve 48 GiB (gc starts, `hostReserveBytes`), cas hard reserve 27.78 GiB (sweep, 507 only below it), lane approach 16 GiB (idle lanes go), critical 8 GiB (cargo refuses). The cache host already reads the new value (`guard-collections.jsonl`: `reserveBytes` 29.8 GB, cap 64.4 GB).
- Consequence to watch: the cache cap now follows free space (70 % of the room above 24 GiB, at most 6 % share = 55.6 GiB, ceiling 60 GiB). Store 11.3 GB now. If the cache fills, free still stays above 28 GiB by the hard bound.

## Self-bounding of the biggest growers
- Test scratch: `reclaim_temporaries` (`🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🦀️.rs`) now also collects `<lane target>/tmp` (policy word `testScratchDirectory`) of every lane, the reserved test lane `d` included. Same rules as compiler temporaries: files untouched for 2 h go always, under pressure also files older than the oldest holder's start, never while a compiler of unknown start runs. Rust test extended (`compiler_temporaries_go_by_age_holder_and_compiler_and_never_under_a_running_one`: stale and fresh scratch file in lane `d`).
- Everything else was already bounded: image sizes are fixed (64 GiB, 16 GiB shards), lanes have the pressure bound (`gcBoundV1`), idle source lanes the 3-recent / 60 min rule, cas the cap in force. The remaining unbounded item is returning freed image blocks while the image is mounted (needs the idle reclaim window).

## Tests and vectors
- `🗄️cas/🧪️tests/🟦️.ts`: reserve laws re-stated for 27.78 / 24 GiB (926 GiB host, 600 GiB, 256 GiB, 100 GiB), cap monotone down to 28 GiB free, laptop case 24 GiB.
- `🗄️cas/🧪️tests/🌊️volume-relief/🟦️.ts`: formula uses 3 % and 24 GiB (passes).
- `🗄️cas/🧪️tests/📋️capacity/🔣️.json`: embedded role updated, 102 new rows around the new reserve (free 20 to 130 GiB, store 0 to 60 GiB, 926 and 228 GiB volumes), `expected` regenerated by the independent Python oracle `🐍️capacity.py` (the TS implementation is compared with it again at test time).
- Pre-existing failures not caused by this change (their sources export symbols that the working tree no longer has): `host-bound-cap`, `allocated`, `owned-volume` (`casHostBoundV1`, `casOwnedVolumePartitionV1` missing), status cases `small-volume`/`host-store`/`equal-age` (`budgetCapBytes`), and a `workspace source closures` case in `🧪️tests/🟦️.ts`. Those suites need their owner's rework against the current partition code.

## State at the end
- Promoted (`SEMIO_REPO_SEAL=promote ... repo doctor --only=tools --language=en`, attempt 5 of the retry loop after promotion-lock waits).
- Tests: cas `🧪️tests/🟦️.ts` 76 pass, 1 fail (`workspace source closures`, unrelated: a 100 MiB default-role fixture); volume-relief and guard pass; Rust `tests::compiler_temporaries_...` passes (run from the built test binary; `repo test-rust` could not name it because the integration test is `unit::tests::...` and the capacity queue was saturated).
- Free fell from 111 GiB to 80 GiB within the hour (concurrent cargo lanes and image re-allocation, about 12 GiB/h as measured before), still 52 GiB above the 27.78 GiB reserve. The 1 MB PUT returned `200 Stored` at 111 GiB free; the re-run at the end queued behind the saturated capacity ledger and was cancelled.

## Follow-ups
- Run the idle image reclaim in the next quiet window (about 19 GiB inside the compiler image are freed but still allocated).
- Rework the suites that test removed partition features (`host-bound-cap`, `allocated`, `owned-volume`) and the `📋️status` vectors (`small-volume`, `host-store`, `equal-age`) against the current code; they fail independent of this change.
- A growth margin above the reserve (3 % = 27.78 GiB, an earlier design in the git history) would keep free at about 55 GiB before the cache cap stops growing; not restored here because the working tree removed it deliberately.
