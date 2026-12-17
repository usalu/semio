# Cargo lane birth waits forever on "host-free" (2026-12-16)

## Root cause (numbers measured with the real ports on this machine)

| Quantity | Value | Source |
|---|---|---|
| Host free | 28.9 GiB (32 GiB later) | `statfs` of the volume |
| Host keep used by the birth | **22.83 GiB** | `max(machine floor 13.5 GiB, shard host floor = 10 % of the 228 GiB volume)`, `cutBirth` in `🧩️image/🟦️.ts` |
| Room for a new image | 6.0 GiB | free - keep (reserve percent unset) |
| Learned need of the draw crate set | **18.0 GiB** | `lane.peaks["3f08bbea4d32/a948c91b1d27"]` = 26.77 GiB (gross, incremental sessions included, ratchet only ever rises), cut to the `reach` of the image cap; `lane.settled` of the same set is 17.5 GiB |
| Gate | `fitted >= max(min(4 GiB, wanted), min(required, wanted))` with `required = learned` | `laneBirthCapacityV1` |

6.0 GiB < 18.0 GiB, so `cutBirth` answers `short`. The birth is "short" because of the learned need against the
volume-scaled host keep, not because of the 15 GiB / 6 % machine floor (that is the smaller of the two keeps).
A new image needs free >= 22.83 + 18.0 = 40.8 GiB; the host has 32 GiB.

**Why a NEW lane every attempt.** The pool holds no reusable lane: the only lanes are the reserved `d` and the product
lane `q7134ea` (never reused for a request), and the shard ledger has no live image to retire. `planPoolAcquireV1`
therefore answers `new`; the refused birth creates no lane directory and released its claim, and the next poll drew a
fresh random id (`p` + 3 random bytes). The lane id in the message was noise, the cause is constant.

**Why retirement frees nothing.** `admitNewLaneV1`/`reclaimIdleLaneImagesForHostFreeV1` retire idle lane images, but
there are none. The first reclaim also asked for a fixed 4 GiB (`minimumBirthBytes`) instead of the real shortfall and
used only the volume floor, not the same keep as the gate.

**Can the lane live in the home image?** By design it never did (a fresh lane waited "without bound", never entering
home). The rust home image is a fixed 26 GiB container (27.9 GB `fixed.dmg`, 14.4 GiB used, 13.0 GiB free); the 96 GiB
is only declared (images above 32 GiB cannot return blocks, "recreate pending"), so there are not 80 GiB unused. The
home image is already paid for on the host, so a lane inside costs nothing extra, but 13.0 GiB free is below the
18.0 GiB learned need plus the 2 GiB home reserve: on this machine it would still wait.

**Env vars.** `SEMIO_UNIT_CACHE_LANE` and `SEMIO_UNIT_CACHE_LANE_ROOT` are outputs of the launcher
(`🚪️launch/🟦️.ts`) into the rustc wrapper (lane id and lane directory, default `d`/none); setting them by hand does not
bypass the pool. `SEMIO_PRODUCT_LANE_BUSY` and `SEMIO_PRODUCT_LANE_WAIT_BOUND` are not environment variables but the
`code` of two typed errors of `acquireProductLaneV1` (`🎯️product/🟦️.ts`). `SEMIO_CARGO_LANE` is gone (agent
session address replaced it). There is no env var or flag that skips the birth gate; `--fresh-lane` only forces a new
lane, which is the same gate.

## Fix (tooling, schema-first, tests green)

Files under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/`:

1. `📍️placement/🟦️.ts`: new pure `laneBirthRequirementV1` (exact aligned requirement, target host free bytes
   including the share cap, bytes to reclaim above the keep; the fixture `birth-reclaim.json` and its SQL oracle
   already existed and failed on the missing export) and `laneHomeBirthV1` (home image holds the learned need beside
   the reserve). Fixture `homeBirth` in `🧪️tests/🧫️fixtures/🔣️.json`, schema `Cases.homeBirth`, Python oracle
   `home_birth`, check in `🧪️tests/🟦️.ts`.
2. `🧩️image/🟦️.ts`: the reclaim after a short birth targets `laneBirthRequirementV1(...).reclaimBytesAboveFloor`
   instead of 4 GiB, and `reclaimIdleLaneImagesForHostFreeV1` uses the same keep as the gate. A new port
   `homeFreeBytes` (real: free bytes of the home mount): when the birth stays short after reclaim and the home image
   holds the learned need plus the home reserve, the fresh lane enters the home image (`home`, `detail: host-free`)
   instead of waiting; no evidence (need 0) still waits. The existing idle-home relocation moves it into an image of
   its own once it rests and the host has room.
3. `🟦️.ts` (pool): a refused birth keeps one lane id (`unborn`) across polls, so the message names one lane; reports
   `poolBirthHome` when the home fallback is taken. Message `poolBirthHome` (en/de) in `🧬️schema/🔣️.json` of
   unit-cache.
4. Tests: `🧪️tests/⏳️birth-wait/🟦️.ts` (one stable lane id; home fallback enters, a too small home waits and is
   born when host room returns; contract header updated). Green: placement (12, with the Python oracle),
   birth-reclaim, birth-wait (5), restart-hold, flavour-need, sessions, pool-model, pool-claims, admission,
   product-retention, lane-reaping, fit, home-lanes. `🧪️tests/💾️disk-admission` fails on a missing
   `laneDemandBytesV1` export of `🧵️lane/🟦️.ts` (another agent's pre-existing test, not touched).

There is no Rust twin of the birth gate (the native lane pool in `🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs` carries
`room_verdict`/`owed_bytes`, unchanged); the Python oracle is the second implementation.

Not changed (proposal): the learned need still ratchets from gross peaks; the gate should use `lane.settled` for
non-incremental (`share`) requests and the peak should decay. Left out because it changes only 0.5 GiB for this set
and needs a product decision on the 10 % shard host floor vs the 6 % machine floor (two floors for one concept).

## Immediate lever

The live `repo` is the 2026-12-10 binary: it now refuses every `repo cargo` before the pool is reached
(`[stale-binary-contract]`: installed repo older than the checkout's Cargo contract), and the self-reinstall
(`repo run repo-mcp:install`, log `/Users/ueli/.local/share/semio/repo/reinstall.log`) is blocked while the live tree
does not promote (`greenPayloadArtifactsV1`, `greenPayloadIdentityV1`, `greenReceiptVerifiedV1` missing from
`⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts`, another agent's half-written change). So
the verification `repo cargo --store=shared --configuration=prototype -- check -p semio-hub-lag-rebootstrap` could
not reach the lane code; it ends in the stale-contract refusal, not a "no room" wait.

Order to restart the draw pipeline:

1. Let the green-generation edit settle, then `repo run repo-mcp:install` (this also activates the fix above).
2. There is no env var or flag for the birth gate. The only lever is host room: the draw lane needs the host to keep
   22.83 GiB and hold 18.0 GiB, i.e. >= 40.8 GiB free (32 GiB now, 8.8 GiB short) or, with the fix, >= 20 GiB free
   in the home image (13 GiB now). Free that space once; every later run reuses the lane (`warm`/`kin`). The
   supported way to return host bytes of the rust image is `repo cache gc --idle`, which currently fails because the
   fleet helper holds the mount; it would return the 9.3 GiB it reports reclaimable (enough: 32 + 9.3 = 41.3 GiB).
   The fleet daemon (`repo replica run`, pid 47068) is shared infrastructure and was not touched.
3. Then run the unchanged `component-granted-30.sh`; the wait line must not appear.
