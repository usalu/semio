# Remote candidate selection, round 7

Blocker: `g1-server-1111` (left open, see "Not fixed").

## Result in one paragraph

The candidate selection in current source is correct and I changed no code. I could not reproduce "no ready checkout candidate" with the source: it is gone, and the installed `repo` now gets past placement. Both `repo fleet run --on g1-m03 test-file <path>` and `--on any` now end later, at the fleet content store (HTTP 507), before any worker is asked. Behind that sits a second, structural obstacle: the worker's `behind` check on the replica cut (below).

## What I checked (evidence)

1. The records of g1-m03 in `/Users/Shared/semio-store/v1/origins/g1-m03/`.
   - `ready.json`: `state=ready`, `ready=true`, `platform="macos"`, `degraded=null`, `refusal=null`, fresh `updatedMs`. A stale `lastFailure` (stage `tools`) does not block.
   - `attest.json`, `activity.json`: present and fresh (see lag below).
2. The reader the installed `repo` uses (`repo --read-fleet workers <store> <nowMs> --origin-only g1-m03`) answers a complete ordered receipt with `liveness=ready`, `recorded=ready`, `recordUpdatedMs` (the field the TS reader needs), `platform=macos`. Reader and writer agree. The native placement worker answers `selected:true` for `ready:true`.
3. Source probes (bun, scratchpad, not checked in) against the live store with the installed binary as the launcher-bound reader:
   - `fleetCheckoutReplicaV1(...).namedSetup({origin:"g1-m03"|"g1-m10", capability:"test", platform:"darwin-arm64"})` returns `{ready:true}`; `peers()` lists g1-m03, g1-m10, g1-m11, g1-m14, g1-m17.
   - Pitfalls that made my first probes misleading and may have misled round 7 too: the capability of `test-file` is `test` (not `checkout-test`; `readyCapabilityAdmittedV1` rejects any name outside the degraded policy list), and the platform key is `darwin-arm64` (not `macos-*`; `ready.json` records the family `macos`, which `checkoutReadyPlatformV1` maps correctly).
4. The old fault came from an older promoted snapshot: the installed front door printed `runs the promoted snapshot 1963a2beacb6 (reason: background-promotion)`; that code printed the fault without any `why` text, which the current client always carries (`why.named-silent`). After the promotion finished, the same command no longer reaches that fault.
5. The scheduler observation of the named path is the first fragile step: `scheduler status timed out for g1-m03` (`worker-observation-timeout`) appeared twice in a source probe while the roster memo was cold. Cost: dynamic import of `🚦️admission` 0.9 s plus the roster call 1.1 s inside the bounded phase. Another agent already switched the bound to the load-scaled `offloadStatusMillisecondsV1`; I left it alone. The import still counts inside the bound, so a cold, loaded coordinator can exceed it.

## Current end state (installed repo, now)

Both spellings end with the same fault, after placement:

> The fleet content store has insufficient storage. HTTP 507 ... The partition has 98 GiB free with a hard reserve of 74.11 GiB. The cache-host store holds 19.43 GiB of its 15.5 GiB cap in force. Largest holders: unit-cache `/Users/ueli/.cache/semio/native-fallback/u` 10.92 GiB; unit-cache `.cache/b/r/m/u` 4.09 GiB; pin `remote-cache-live-72597` 2.61 GiB.

So the coordinator cannot upload the request to its own content store: this is the fleet-store-full path (`FLEET_STORE_FULL_REASON_V1`), correct behaviour for a store over its cap. Collecting is a maintenance decision (`repo cache cas gc`, `repo cache gc --area=...`); I started `repo cache cas gc --dry-run` only (it exceeded the 120 s tool timeout and runs in the background; it removes nothing). I did not delete any cache.

## Second obstacle behind it: the cut cover is unreachable

With the source client and the roster warm, placement passed and the worker refused with `remote-operation/behind` ("the replica of this machine does not hold the revision of the requester: g1-m02, g1-m08, g1-server"), which the failure mapper turns into the decline `no-idle-machine` (`FAILED_PRECONDITION` without a known prefix, `🩺️failure/🟦️.ts`).

Measured on the live store (cut of g1-server vs published cut of each worker):

| worker | attest age (s) | origins behind |
| --- | --- | --- |
| g1-m01, g1-m15, g1-m20 | 1-11 | none |
| g1-m03, g1-m10, g1-m12, g1-m14, g1-m18 | 14-72 | g1-m02, g1-m08, g1-server (m10: m02, server) |
| g1-m06, g1-m13, g1-m16 | 176-333 | 3-7 origins |
| g1-m05, g1-m19 | 26812 / 898007 | nearly all |

Cause: the worker answers `replica.cut()` from its own published `attest.json` (`fleetCheckoutReplicaV1.cut`), which is rewritten every 5 s at best and in practice every 15-300 s on a busy daemon (388k files, turn 5 s). The requester's cut is its own attestation and the writers g1-m02, g1-m08 and g1-server append continuously. Requester cut newer than worker attestation is the normal case, so `checkoutTestCoversV1` over all 23 origins within `wait.replicaMilliseconds` (8 s) is almost never true. The replica itself catches up in about one second; only the published number is stale.

Not fixed here because every sound variant changes the consistency contract ("a replica that stays behind is not served, never guessed"):
- (a) the worker computes its applied cut live (not from `attest.json`) when asked; needs a live cursor reader from the daemon/native reader, schema-first with a Rust twin;
- (b) the requester takes `need` from a cut older than the fleet attestation age and computes the overlay against that base;
- (c) a bounded per-origin lag allowance in `Policy.wait`, with the digest check of the files carrying the guarantee.
I recommend (a). Tests belong next to `checkoutTestCoversV1` (`🔬️checkout-test/🧪️tests`) and the worker (`🔬️checkout-test/👷️worker`).

## Fix implemented after the coordinator's go-ahead: the live replica cut

Decision: option (a). The worker (and the requester) read the cut of their replica live; the published `attest.json` is no longer the source of `replica.cut()`. The rule stays: a replica that is behind, or whose cut is unknown, is never served.

Design, schema-first:
- Schema `fleet-status/🧬️schema/🔣️.json`: `ReplicaCutRecord` (`version`, `origin`, `wallMs`, `cursors{origin: {segment, bytes}}`, closed shape) and `ReplicaCutPolicy` (`replica-cut.json`, fresh 30 s, heartbeat 2 s, 64 KiB, 512 origins). Added to the compact runtime (`🗜️runtime`, regenerated; its equality test passes, 6 tests).
- Writer: the replica daemon (`🔁️replica/🟦️.ts`) publishes `.cache/f/replica-cut.json` from `replica.cursors` each turn after `attest()`; written on movement and as a heartbeat (`✂️live-cut/🟦️.ts`, `createReplicaCutPublisherV1`, tmp + rename, never throws). The record is the live memory of the daemon, so it follows every applied event of that turn instead of the 15-300 s attestation cadence.
- Reader, TS: `readReplicaCutV1` (retained) and `readNativeReplicaCutV1` (launcher-bound native reader, `--read-fleet replica-cut <worktree> <now>`, section added to `readNativeFleetV1`). Both serve only a fresh (|now - wallMs| <= 30 s), closed-shape, bounded record; anything else is `undefined`. `fleetCheckoutReplicaV1.cut()` uses the native reader when the launcher binds one, else the retained reader; no fallback to the attestation.
- Reader, Rust twin: `fleet-status/📥️readers/✂️replica-cut/🦀️.rs` (same schema, same bounds), routed in `🧭️native/🦀️.rs`; the crate gained the `semio-framework-schema-validator` dependency.
- Shared cases: `✂️live-cut/🧪️cases.json` (12 cases) drives the TS test and the Rust test.
- Refusal text: `checkoutTestBehindDetailV1` renders per origin `origin requester-segment:bytes > replica-segment:bytes` (`-` when the replica has no cursor or no live cut), at most 6 origins. The en+de texts `refusal.behind` (checkout test) and `fault.behind` (remote operation) now explain that notation and name both cuts. The old literal `no cut published` is gone.

Verification:
- TS: new `✂️live-cut/🧪️tests/🟦️.ts` (3 pass: shared cases, publisher cadence, damaged/oversized file), new `🧭️replica/🧪️tests/live-cut.test.ts` (2 pass: cut is the live record not the attestation; both cuts named). Updated expectations of `zero-wait.json`, `zero-wait-revision.json`, `🔬️checkout-test/🧪️tests/🟦️.ts`; replica and checkout-test suites: 48 pass, 1 fail (H159, a `needs` condition schema case in the validator of `dependency-image-headroom`, unrelated to this change).
- Remote-operation suite: 10 failures remain that exist independently of this change (fake-replica fixtures expecting the old reader-path message, CAS reserve texts, ...). Not touched.
- Rust: NOT run. `repo test-rust semio_framework_repo_fleet_status_readers::replica_cut` is refused by the cargo disk gate (`/Users/ueli/Documents/semio/.cache/b/r/m` has 6.8 GiB free, gate 8 GiB; freeing it needs `repo cache gc`, which the coordinator said to leave alone). Run it once space is freed. I checked the Rust by hand against the shared cases and the validator source (`propertyNames`, `maxProperties` are supported by `compile/🦀️.rs`).
- Live proof: not possible yet. It needs the installed `repo` to be rebuilt and installed on the coordinator and on the workers (daemon writes the record, native reader serves it); the coordinator runs installs. Until a worker's daemon runs the new code there is no `replica-cut.json` and `behind` text will read `origin need > -`.

## Files changed

Source (paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/`):
- `📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json`, `.../🧬️schema/🗜️runtime/🟦️.ts`, `.../🧬️schema/🗜️runtime/🔣️.json`
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts` (section `replica-cut`)
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️.rs`, `.../🧭️native/🦀️.rs`, `.../📦️packages/🦀️rust/Cargo.toml`, new `.../✂️replica-cut/🦀️.rs`, `.../✂️replica-cut/🧪️tests/🦀️.rs`
- `🤝️shared-worktree/🔁️replica/🟦️.ts` (publisher wired in the daemon turn), new `🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts`, `.../🧪️cases.json`, `.../🧪️tests/🟦️.ts`
- `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts` (live `cut()`, detail), `.../🔬️checkout-test/📐️policy/🟦️.ts` (`checkoutTestBehindDetailV1`), `.../🔬️checkout-test/🧬️schema/🔣️.json` (texts), `.../🛰️remote-operation/🧬️schema/🔣️.json` (texts)
- Tests: `.../🧭️replica/🧪️tests/live-cut.test.ts` (new), `.../🧭️replica/🧪️tests/zero-wait.json`, `.../🔬️checkout-test/🧪️tests/zero-wait-revision.json`, `.../🔬️checkout-test/🧪️tests/🟦️.ts`

Housekeeping: my background `repo cache cas gc --dry-run` was killed; nothing was collected or deleted.

Blocker `g1-server-1111` stays open until the installed binaries carry this change and a run reaches a worker.

## Next steps for the coordinator

1. Free the cache-host store (cap 15.25-15.5 GiB, holds 19.43 GiB) with `repo cache cas gc` / `repo cache gc`, then rerun the two commands.
2. Decide the cut-cover design above; expect `no-idle-machine` from `behind` until then.
3. Probe scripts for reproduction are in the scratchpad `/private/tmp/claude-501/s/799546509126/scratchpad/` (`probe.ts`, `probe2.ts`, `probe3.ts`); they are not part of the repository.
