# Lane birth refused with host-free (2026-12-15)

## Root cause
- The lane image is sized from the recorded peak of its crate set (`.cache/b/r/m/u/lane.peaks`: 28.47 GiB, 21.6 GiB, 20.1 GiB for `*`). Those peaks include Cargo incremental sessions; real lanes are < 1 GiB, settled sizes 5 to 9 GiB.
- `nativeImageLaneSizingV1` gives need 18 GiB (clamped by the cap 27.39 GiB), so want = 27 GiB.
- `nativeImageShardCapacityV1` requires `free - hostFloor(228 GiB volume) = 46.03 - 22.83 = 23.2 GiB >= want 27 GiB`, so the answer is `host-free`, for every crate set with a peak above about 15.5 GiB. No `minimumFreeBytes` was involved (the log shows no shortfall).
- The designed escape, `cutBirth` (cut the birth to the room; the image grows later in place), was dead: the rust `imageShards` policy never declared `hostFreeReservePercent`. Its keep was also the machine floor (13.5 GiB) rather than the shard floor (22.83 GiB), so a cut would have been refused again.

## Fix
- `budget/🔣️policy.json`: rust `imageShards.hostFreeReservePercent: 66` (the field already existed in the schema).
- `pool/🧩️image/🟦️.ts` `cutBirth`: `hostKeepBytes = max(machine floor, nativeImageHostFloorBytesV1(volumeBytes))`.
- Probe over all 18 affinities: no `host-free` left. At 46 GiB free a lane is born at 23 GiB.
- Safety kept: a host with 25 GiB free (2.2 GiB beyond the floor, under the 4 GiB smallest birth) still waits.

## Test
`pool/🧪️tests/⏳️birth-wait/🟦️.ts`: two new cases (cut birth at 23 GiB; still waits at 25 GiB free). `repo test-file`: 6 pass, 0 fail.

## Without the fix
Needed free space: 27 + 22.83 = 49.83 GiB, i.e. about 3.8 GiB more than the 46 GiB now free.

Probes: `lane-cutbirth-probe.ts`, `lane-affinity-probe.ts`.
