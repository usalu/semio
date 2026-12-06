ready to land: FQ1a (/Users/ueli/semio-wave-sp/1205/FQ1/a, 10 files, after FV1b,PN1d,FV2b3,CB1b) and FQ1b (/Users/ueli/semio-wave-sp/1205/FQ1/b, 9 files, after FQ1a,FS2d,N5f,N6c,CB1b); precheck status in the last section; proven on a private overlay of FV1b + FQ1a + FQ1b, not on ST1's `repo stage chain` (cold build 44 min at load 50+).

# FQ1 (12/05): fleet worker qualification, typed outcomes, store preflight

## Dedupe (first section, as the brief asks)
- **Skipped reported as passed is already fixed in the queue, not here.** FV1a2 (`testFileResultV1`: a remote `skipped` or unproven row aggregates `failed`, never `passed`; `remote-truth` kinds incl. `zero-case`), FV2a3 (a local unmet skip aggregates `incomplete`; `remote-operation test-file` uses `remoteTruthV1`) and FV2b3 (one `Status` per remote test: source proof, worker, toolchain, executed cases, capacity delay, last progress, first failure) cover the correctness bug and the one-status-line item. I verified the FV1 reproduction (`skipped` Cargo row -> `passed`, exit 0) is red on live and green on FV1a2 by reading `W/result-FV1.md`/`result-FV2.md` and the stage trees; I wrote no parallel aggregator.
- **Worker admits Cargo only with the managed Rust and workspace files** is FV1b (worker verifies with `provisioning: "never"`, condition `cargo-workspace`). FQ1a builds on it: FV1b answers `unmet` after the upload and a round trip; FQ1a makes the worker advertise the proof so the request is never uploaded to an unqualified worker.
- **503 Busy** is CB1b/CB2b (busy stamp, lanes), **507** is FS2d (full cause, capacity), FO1e (health probe). FQ1b does not touch their server side; it adds the missing client side before upload (413 and exact 507 room).
- Not covered by anyone before: a protocol epoch visible in the launcher's decision, the typed four-way outcome, the pre-upload fleet check, the pre-upload store status check, and 413 before upload.

## FQ1a: qualification and typed placement (new module `checkout-test/🎖️qualification`)
- **Epoch.** The existing property `semio-checkout-test=<formatValue>` already is the protocol epoch (every request requires it, every worker advertises it). It is now named so and read by one function (`checkoutEpochV1`); no second epoch constant.
- **Worker receipt.** `detectWorkerCheckoutTestsV1` proves each class of `🔣️.json` (`cargo-test`: managed `rust` + condition `cargo-workspace`) with the same evaluator and the same verify-only ports FV1b uses, and advertises `semio-checkout-test-qualified=cargo-test` only when it holds. A proof that throws or fails leaves the class out. Proof is taken at worker start like `detectWorkerRustcV1` (known gap: follow-up 1).
- **Launcher.** A request whose needs name managed `rust` requires that row in its platform (`checkoutTestPlatformV1`, new optional parameter). Before any session or upload, `offloadCheckoutTestV1` asks the replica for the fleet's workers (`replica.workers`, the existing `fleetWorkersV1` memo) and `checkoutPlacementCheckV1` answers:
  - `incompatible-launcher`: workers are registered and none advertises this epoch; names each worker and its epoch (or none).
  - `refused-placement`: workers serve the epoch but none offers every required row (`unqualified`: some row is offered by nobody; `unavailable`: only draining workers offer it); lists the missing `name=value` rows and the worker count.
  - otherwise the request goes on; an unknown fleet never blocks (the scheduler decides).
  Both end as `local` with reason `no-compatible-worker` (the callers' existing "no capable worker" path), a bilingual detail, and the typed value in the new optional `placement` field.
- **Typed outcomes.** `checkoutPlacementOutcomeV1` maps every client outcome to one of `executed`, `skipped` (worker `unmet`), `refused-placement`, `incompatible-launcher`; `checkoutPlacementLineV1` renders en/de. Schema-first: `🧬️schema/🔣️.json`; texts in `🔣️.json`.
- **Tests (TDD, independent oracle).** Python model `🐍️.py` of the fleet check; 8 hand vectors (the GIS unqualified Cargo test, old workers without the epoch, only a draining qualified worker, own machine only, empty fleet, ...) plus 400 seeded fleets, compared with the code; Ajv validates vectors and outcomes; client tests with a fake replica (no session opened on refusal; qualified worker lets the request reach `ship` with the epoch and the qualified row on the action platform); worker test for the advertised rows.

## FQ1b: ask the store before uploading (new module `offload/🩺️store-preflight`)
- **Before.** The client computed missing blobs and wrote them; a store entry limit smaller than the local policy (413) or a volume without room (507) surfaced only after the upload as a bare status, a 60 s deadline or a thrown error.
- **After.** `GET /status` of the store (entry limit, `readOnly`, `casCapacity` free minus reserve) is judged against the plan (largest entry, bytes that travel) after the `missing` call and before the first write: 413 -> `inputs-too-large`; 507 or read-only -> `infrastructure` with `answered 507 Insufficient storage` (so `fleetStoreRefusalV1` and the local-fallback notice recognise it) and the store-full memo is written; 503 with a short `Retry-After` is waited for once, a still busy store is a typed 503 decline. A status that cannot be read (no route for the identity, malformed, down) never blocks; reachability stays with the FO1e health probe.
- **Wiring.** `openOffloadSessionV1` attaches `preflight` to the session (real store only; injected content keeps the old path), the checkout client hands it to `shipOffloadActionV1`, which calls it only when blobs are missing.
- **Tests.** Python model of the verdict (8 hand vectors incl. the Raster 413 and Layout 507 shapes, 500 seeded stores), Ajv, fake transports for answered/busy/unreadable status, one retry for a recovering store, a `shipOffloadActionV1` test that sends no byte when refused.

## Proof (overlay `~/.l/3f08/boot-FQ1` built from live + FV1b + FQ1a, FQ1b copied on top; nice 15 via proof-slot; direct bun, `--timeout 120000`, pinned Python 3.14.4)
| Run | Result |
| --- | --- |
| qualification + store-preflight tests | 16 pass, 0 fail, 1021 expects |
| neighbours: checkout-test tests, scheduler, target-platform, replica, offload tests | 107 pass, 2 skip; 1 fail `workspaceRootFromV1(root)` in `offload/🧪️tests` (environmental: the overlay's own `.cache/f/machine.json` is found from the test's cwd; the line is untouched) |
| stage-restricted tsc over 12 .ts files (stages + FV1b) | 0 errors in stage files; 3 errors in `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody` (peer churn, untouched) |

Before/after: before, a Cargo test sent to a fleet of 14 compatible workers none of which proved the toolchain was uploaded, placed and answered `unmet` after the round trip (or ran the install for an hour); after, it ends before the session opens with one typed line naming the missing row and the worker count (measured as: 0 sessions opened, 0 blobs written in the client test). A 413/507 now costs one `/status` read instead of the upload.

## Not done / follow-ups
1. Worker qualification is proven at start only. Re-advertise when the toolchain appears or disappears (needs a re-registration path in the sidecar agent; `🛰️sidecar/👷️agent` is touched by SL1/CB2b, so it waits for them). Until then a worker that installs Rust later needs its normal restart, as for `detectWorkerRustcV1`.
2. The typed outcome is returned on `local` only; `done` and `unmet` map through `checkoutPlacementOutcomeV1` where the caller wants it. FV2b3's `Status` line should carry `kind` (executed/skipped/refused) from it; a follow-up on FV2b3's schema after it lands.
3. `remote-operation` (cargo `run <target>`) has its own client and does not call the placement check yet.
4. Not run: `repo stage chain`, a real worker, `repo land check`. The 2 overlay-wide failures above are not from this change.
