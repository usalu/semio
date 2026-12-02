# Actor Typegen Hang: Async Store Reads of the Fleet Install Layer

## Symptom

`@semio-tech/framework-actor-rs:build` (nx) stuck for over 70 minutes after `[script] actor:typegen-export · Source admitted: 1/1 semio-build-scheduler`. All five processes (42088, 42099, 42101, 42105, 42189) idle in `kevent64` on the main thread, 0 % CPU, connected by Unix sockets only. No cargo process, no package-cache lock holder, `repo leases status` clean.

## Diagnosis

- `typegen` -> `exportActorTypegen` -> `runAdmittedCargoCommandV1` -> `launchRepositoryCargoV1` -> `prepareRepositoryCargoSchedulerV1`. "Source admitted" is printed by `withRepositoryCargoInputsV1` for the scheduler crate; the next step is `shareSchedulerBuildV1`.
- The cargo phase ledger (`.cache/b/r/m/timing/cargo-phases.jsonl`) has rows of pid 42105 only for `store begin/ready`: the launch never reached `profile begin`, i.e. it is inside the scheduler preparation.
- `sample 42105` shows the main thread idle and one `Bun Pool` thread blocked in `openat$NOCANCEL`: a promise-API `open`/`readFile` in the worker pool. `ls /Volumes/semio-store` times out right now (NFS, held for the network volume consent).
- `shareSchedulerBuildV1` -> `fleetSetupOutputV1` -> `fleetInstallAcquireV1` -> `fleetInstallManifestV1` does `await stat(<store>/v1/fleet/install/<key>.json)` (the stat answers) and then `await readFile(...)` (the open never returns). The await has no deadline, the event loop is free (hence `kevent64`, heartbeats still print) but the task never continues. Nothing in the fleet fetch layer asked the store gate: the earlier fix gated only synchronous touches ("promise-API scans" were left out).

## Root cause

Every asynchronous touch of the group store by the fleet fetch layer (install manifests, restore, publish, blobs, setup records, crate and uv seeds) was ungated. A store whose opens are held leaves the pool thread and the awaiting task pending for ever.

## Fix

`fleet-fetch/🟦️.ts`: new `fleetFetchSettleV1(context, gate)` settles `storeGateV1` (5 s deadline, typed verdict) and answers a context without `storeRoot` when the store is not `ok`; every fleet tier already treats that as a plain miss. The reason is said once per store and verdict in English and German (`context.say`, default stderr).

Called at the entry of every async door that touches the store: `fleetBlobOpenV1`, `fleetBlobPublishFileV1`, `fleetBlobPublishBytesV1`, `pinnedFetchV1`, `fleetInstallManifestV1`, `fleetInstallRestoreV1`, `fleetInstallPublishV1`, `fleetInstallAcquireV1`, `fleetSetupOutputV1` (so also the scheduler share and cargo tools), `fleetCratesPublishV1`, `fleetUvPublishV1`, `fleetUvRestoreV1`, `fleetUvClaimV1`. The scheduler is then built locally while the store is skipped.

## Tests

- New `fleet-fetch/🧪️tests/🚪️store-gate/🟦️.ts` with language-agnostic `🔣️.json` (all five probe states: kept or removed store, two notice lines once) and a missing-store case: blob open and manifest read answer a miss, `fleetSetupOutputV1` builds exactly once, the store is never created.
- Results (bundled bun, one file per process): store-gate 7 pass; claim-wait 4, staging 1, fleet-fetch 8, install 30, setup 11, mirror 2, native-helpers fleet 3, gate law 2: all pass.
- Failing and unrelated (fail before any store touch): `🐍️uv` seeding test (uv's own pointer format differs from our reader), `🦀️crates` real cargo test (rustup has no default toolchain), `🎟️work-claim` unreachable-server test (5 s timeout of the test itself).

## Known limit

A verdict lives 30 s; a store that starts holding opens inside that window can still block one call (same accepted limit as the store gate). The pool-side backstop is still not implemented.
