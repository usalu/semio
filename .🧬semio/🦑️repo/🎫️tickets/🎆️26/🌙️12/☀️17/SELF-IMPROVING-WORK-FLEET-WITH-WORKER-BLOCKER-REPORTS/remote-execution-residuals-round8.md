# Remote execution residuals, round 8

## Fixed failing tests (roots)

| test | root | fix |
| --- | --- | --- |
| `fleet-ranking.test.ts` "effective memory budget" and "incomplete named observations" | The named-worker path asks `replica.namedSetup` (the contract since the named setup observation); the fake replicas still had only `peers`, so placement was never reached. | Fakes carry `namedSetup` (ready, and the incomplete-observation error thrown from it). Code unchanged. |
| H159 checkout-test request schema | The request schema pattern for `needs.system` was `^[a-z][a-z0-9-]{0,40}$`, but system needs are the command ids of `test-file/🔣️.json` `needs.system` (`sw_vers`). The code was wrong, not the test. | `needs.system` pattern allows `_` (`🔬️checkout-test/🧬️schema/🔣️.json`). |
| scheduler "restarted worker replaces older process" | Contract `placementReplacedV1`: an older process that still runs an action and was heard from within the 30 s grace is drained, not dropped. The test expected a drop for a worker with a running task. | Test now advances the clock past the grace for the drop case; a new test asserts the drain case (kept, draining, no `worker-replaced`, finishes its task). |

## Measured per-file memory budget for `test-file`

- Existing record reused: the checkout-test gate peaks (`<memoRoot>/.cache/f/gate-peaks`, key `test-file_<sha16(path)>`, `readUnitPeakV1`/`writeUnitPeakV1`), written after every offloaded checkout test, turned into a need by `checkoutTestNeedV1` (margin 11500 bp, 512..8192 MB, policy `measured`). No new store.
- Schema first: catalogue `remote.measuredBy: "paths"` (`⚙️operations/🧬️schema`, `🔣️catalog.json`, compact runtime regenerated). `memoryMegabytes: 3072` stays in the catalogue as the default for files without a measurement.
- `📐️policy`: `remoteMeasuredMemoryMegabytesV1` (max over the paths; measured file by peak, unmeasured by default), `remoteMemoryFloorMegabytesV1`; `remoteBudgetV1` no longer lifts a measured operation back to 3072. New `📏️measured/🟦️.ts` reads the peaks by workspace-relative path; `⌨️command` uses it for the memory budget and for the `--on any` candidate room (explicit `--memory` and `--headroom` still win).
- One number: the client puts `remoteBudgetV1(...).memoryMegabytes` into `semio-peak-mb` (scheduler placement and headroom), ranking uses the same need, and the worker's headroom check calls the same `remoteBudgetV1` with the request budget. A test asserts client and worker budgets are equal.
- Tests: `🧪️tests/📏️measured/` (JSON vectors, Python oracle recomputing the formula, real store round trip). 4 pass.

## Residuals

- Fleet-run executions do not record a peak themselves; the peaks come from checkout-test offloads (same key), so a file never offloaded stays at 3072 until its first measured run.
- The declared file-budget table (`file-budgets`) is not consulted by this path (it is by `repo test-file`); a heavy file with no measurement yet still gets the default.
- Failures that exist independently and were not touched: remote-operation `🟦️.ts` (catalogue list lacks `cargo build`, policy `fallback.variable`, graph headroom 12288 vs 6144, two named-worker fault codes), operations `--output=x` flag validation.
- Not run: Rust twins (no Rust change). Coordinator re-install needed for live effect.

## Round 8b

### Known failures, decided per contract (source of truth: schema and catalogue)

| failure | verdict | fix |
| --- | --- | --- |
| catalogue list lacks `cargo build` | Catalogue declares `cargo build` remote (`pins.operations`, `build.test.ts`). Test was stale. | Test list includes `cargo build`. |
| missing `fallback.variable` | Schema `Policy.fallback` requires `variable`, `off`, `worker`; the policy value lacked two and the command hard-coded them. Code wrong. | `remote-operation/🧬️schema` policy carries `variable: SEMIO_FLEET_RUN_FALLBACK`, `off: off`; `remoteRunLocalFallbackEnabledV1` reads them from the policy. |
| graph headroom 12288 vs 6144 | Catalogue `graph` is 6144 MB (lowered deliberately earlier). Test stale. | Test expects 6144. |
| named-worker `worker-checkout-unavailable` x2 | Named setup observation is the contract: the requester fake answered `ready` for every origin, so the unavailable target was never refused. Test fakes wrong. | Fakes answer `namedSetup` per origin (only the real worker ready). Code unchanged. |
| `run --on m1 run` must throw | `remoteRunArgumentsV1` defers validation to `resolveRemoteOperationV1` (its documented contract); the `task` words argument (`min 1`) is refused there. | Test asserts the resolver refuses with `refused-argument`. |
| operations `--output=x` | Two catalogue flags named `--output` (cargo: directory; run: stream style). The test picked the first by name, not the one of the operation. | Test picks the flag declared for that operation. |

Also fixed, same root as round 8 (fakes without `namedSetup`): `cad-budget`, `cas-recovery`, `scheduler-preparation` tests.

### Fleet-wide measured peak

- `📏️measured`: `remoteMeasuredRecordV1` records the peak the worker measured (action metadata RSS, `outputs.peakMegabytes`) into the same `gate-peaks` store, same key (`test-file_<sha16(path)>`), same learning rule (`writeUnitPeakV1`); the bounds (margin, 512..8192) apply at read in `checkoutTestNeedV1`, unchanged. One shared store path helper for reader and writer.
- `🔌️client`: after a non-faulted result of any placed operation the client calls it. It records only `test-file` with exactly one path and exit 0/1 (a run of several files cannot be attributed to a file, a kill is not a measurement).
- Tests (`🧪️tests/📏️measured/measured.test.ts`): store round trip with learning and bounds, negative cases, and a full `runRemoteOperationV1` through fake ports showing a never-offloaded file converges from 3072 to 2300 (2000 x 1.15).

### Results

Pinned bun 1.4.2, by path: remote-operation `🟦️.ts` 39 pass, operations `🟦️.ts` 23 pass, `measured`, `fleet-ranking`, `build`, `cas-recovery`, `cad-budget`, `scheduler-preparation` green.

### Remaining independent failures (not touched)

- `short-overlay-ownership.test.ts` (`o-0123456789ab` not protected by `remoteCleanProtectedNameV1`).
- `⌨️command/🧪️tests/🟦️.test.ts` Process fallback/cut cases (usage error), `🧾️process-matrix` (3 tests), `🎯️placement/🧪️tests/🏷️names` (short names).
- Multi-file `test-file` runs record nothing; coordinator re-install needed for live effect.

## Round 8c

Pinned bun 1.4.2, by explicit path. Rule applied per failure: the schema and the current contract decide which side is wrong.

| failure | verdict | fix |
| --- | --- | --- |
| `short-overlay-ownership` (`o-0123456789ab` unprotected) | Code wrong, a data-loss risk. `withShortLandSourceOverlayV1` (`🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short`) creates `<base>/o-<12 hex>` overlays under the lease of the snapshot store, never a remote marker. `remoteCleanProtectedNameV1` never knew them, so `repo fleet clean o-<12 hex>` removed a live overlay (the name matches the clean pattern, is no `w-` overlay and so skipped the marker check). | `🧼️clean/🔣️.json` + `🧬️schema.json` own `shortOverlayPattern` (`^o-[0-9a-f]{12}$`); the predicate protects it case-insensitively, independent of lease observation. |
| `dev process-matrix` parse, local fallback, cut cases (`⌨️command` x2) | Code wrong. The `dev process-matrix` registration (schema owned by `🧾️process-matrix/🔣️.json`) was never in the table, the parser had no `--source-cut`, the client never shipped `retainedSource`, the fallback ran a bare argv. Test wrong in one place: the cancel fake took the signal as 2nd argument, the contract `RemoteLocalRunV1` passes `{root,environment,signal}`. | Table adds the registration. Parser admits exactly one lowercase 64-hex `--source-cut` (flag name from the process-matrix schema) and returns `retainedSource`. Client carries `retainedSource` (only for that operation, no native source or overlay), verifies the signed outcome with `processVerify` or the fleet registry. Fallback runs `./📜️script.ts dev process-matrix --source-cut=<digest>`, accepts exit 0 only when `readProcessMatrixWorkerTerminalV1` accepts the complete local evidence, a throwing local run after abort is `cancelled`. `RemoteOperationRequestV1` type gains `retainedSource`. Test fake fixed. |
| `🧾️process-matrix` x3 | Mixed. (1) Test wrong: four tests created folders under the ticket `07/23/GET-PROCESS-WORKING-END-TO-END/🗑️generated`, which no longer exists (generated folders are deleted at close); they now use `SEMIO_TEST_ARTIFACT_DIR` or the temp folder. (2) Test fixture `portable-cut.json` was missing: created from the lexical oracle (cases chosen where oracle and implementation must agree). (3) Code wrong: table lacked the row (above); checkout snapshot had `Selection.portableDependencyBindings` in its schema but no implementation, so a held cut never reported it; the dev birth schema lacked `ProcessMatrixProtocol` and `ProcessMatrixRequest`, which `🌱️birth`, `📸️matrix-source` and the worker capture path read. | Snapshot request takes `portableDependencyBindings` (map binding -> bound store): a link proved to resolve to its bound store is omitted, the selection and receipt carry `portableDependencyBindings: true`, `withExistingCheckoutSnapshotV1` reports it. Birth schema declares `ProcessMatrixProtocol` (prefix, `--capture-cut`, `--source-digest`, release, packages `stdio,gis,space,process`, browser launch, 2048 MB capture reserve, artifacts `.cache/process-matrix`) and `ProcessMatrixRequest`. |
| `🎯️placement/🧪️tests/🏷️names` | Already green when run (3 pass); no change. | none |

### Results

`short-overlay-ownership` 1, `⌨️command` 7, `🧾️process-matrix` 9, `🏷️names` 3 pass. The other tests of `🚀️offload`, `👷️worker` and `🧼️` still pass (35 files run).

### Remaining, independent (not touched)

- `🧾️process-matrix/🚦️readiness/🧪️tests` 3 fail: scheduler matching of the signed `process-matrix` observation expiry and the `⌨️command/⚙️runtime` readiness publication wiring (`READY_STAGES_V1` workspace stage). Separate readiness feature.
- `🚀️offload/🧪️tests/cache-health.test.ts` "named operation reports HTTP 503" fails after 59 s (session refusal path).
- `🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/portable-bindings.test.ts` needs `observeCheckoutSourceDigestV1` and a three-argument `withCheckoutSnapshotV1` that are not implemented; only the capture selection was added (what the Process matrix tests need).

## Round 8d

Pinned bun 1.4.2, each file by explicit path. The schema and the current contract decided which side was wrong.

| failure | verdict | fix |
| --- | --- | --- |
| `🧾️process-matrix/🚦️readiness` (3 tests) | Code wrong in two places, test right. (1) The scheduler's `placementCompatibleV1` called `remoteExecutionPlatformMatchesV1` without the scheduler clock, so the signed observation expiry was judged against the wall clock, not `nowMs` of the dispatch round. (2) The runtime never published the advisory observation and the `workspace` ready stage never carried the enabling variable. | `placementCompatibleV1` takes `nowMs` (planDispatch, idle count, free-in prediction pass theirs). `⌨️command/⚙️runtime` publishes with `publishProcessMatrixReadinessAdvisoryV1` after the producer released (`finally{prepare?.finish();}`), failure contained, only on exit code 0. `readyToolWarmEnvironmentV1` sets the schema's `policy.environment` for the `workspace` repo stage `run-many` only and strips it everywhere else. The capability name stays one value: the readiness schema's `policy.capability` (`process-matrix`), which is also in the remote-operation schema capability list; a worker advertises it only through `workerRemoteCapabilitiesV1` while its signed observation is fresh. |
| `cache-health` HTTP 503 (59 s) | The probe is right: schema `cacheHealthRetryMilliseconds` says a 503 is a busy but reachable cache and is asked again until the probe's own deadline (the `cache-health-retry` fixture pins it). The test was stale: it expected one probe per call while the deadline is load-stretched up to 60 s (59 probes at load 70). Two real defects found: the bounded phase ending at the same instant as the probe's own deadline reported `timeout` although the last answer was a 503, and the deadline could not be injected. | A last observed 503 is reported as `http 503` when the bound fires. `OffloadPortsV1.probeMilliseconds` (like `uploadMilliseconds`) bounds the probe. The test sets 1900 ms with `retry-after: 1` (exactly two probes, memo for the second call). 13 pass over `cache-health` and `cache-health-retry`. |
| `portable-bindings.test.ts` | The test describes the intended API; three other tests of the module (`exact-capture`, `process-matrix`, `matrix-source`) and the birth error key `process.build.exact-checkout-generation-required` already depend on it. | `observeCheckoutSourceDigestV1(request)`: same selection (`checkoutSelectorV1`, now shared with the capture) and stable-tree observation, hashes in place, creates nothing, returns the digest a capture would seal. `CheckoutSnapshotRequestV1.expectedDigest`: validated as 64 hex, refuses with `build.exact-checkout-generation-required` before publishing, no pre-capture prune, a retained generation of that digest that no longer verifies is refused, not repaired. `withCheckoutSnapshotV1(request, body, scope?)`: `scope` receives `capture(bindings, signal)`; the capture (and `guardWrite`) runs inside it, `body` after it; the proved bindings come from the scope. A real `node_modules` that holds only the schema's `GeneratedDependencyCache` (`.vite`) is not selected (non-empty only). All 19 test files of the module pass (32 tests). |

### The two values a previous agent chose

- 2048 MB capture reserve (`ProcessMatrixProtocol.sourceCaptureReserveMegabytes`): not measured anywhere. Kept, but now pinned to declarations by a test: it equals the largest `dev` resident prior in `🌡️host-capacity/🛰️resident-servers` (`priorMegabytes` 2048 of the playground engines) and is below the 4096 MB of the `dev process-matrix` registration (`🧾️process-matrix/🔣️.json`). A measured value would replace it.
- `.cache/process-matrix`: was declared nowhere and would have been collected as an undeclared directory after 7 days. The native ledger root is exactly full (sum of tree budgets equals its `maximumBytes`), so the area went where the other acceptance evidence lives: ledger area `process-matrix` in the `repository` root (512 MiB, 14 days unused, quiet custody, writer: dev birth), and `artifactPath` is now `.🧬semio/🦑️repo/⚡️cache/process-matrix`. A test in `🌱️birth/🧪️tests/process-matrix.test.ts` requires the artifact path to be exactly one declared ledger area.

### Remaining, independent (not touched)

- `🛠️dev/📸️matrix-source/🧪️tests/disk.test.ts`: needs `isProcessMatrixSourceDigestV1` and friends that `📸️matrix-source/🟦️.ts` does not export (feature in flux).
- `🌱️birth/🧪️tests/process-matrix.test.ts`: 2 older tests fail on `rootDevPlaygroundRequestV1` and a duplicate export `relieveUnitCacheHeadroomV1` in `📦️packages/🟦️typescript/💾️storage/🟦️.ts` (concurrent edit).
- `🗓️scheduler/⚖️placement/🗣️standing` 15-worker evidence test: wording of the memory line ("in its capacity ledger above the machine floor").

## Round 8e

Pinned bun 1.4.2, each file by explicit path. All three files green: `matrix-source/disk.test.ts` 9 pass, `birth/process-matrix.test.ts` 4 pass, `placement/standing/tests` 5 pass.

| failure | verdict | fix |
| --- | --- | --- |
| `🛠️dev/📸️matrix-source/🧪️tests/disk.test.ts` | Test describes the intended API: `🌱️birth` already imports `isProcessMatrixSourceDigestV1`, `isProcessMatrixWorkerReadinessV1`, `publishProcessMatrixWorkerReadinessCommandV1`, `readProcessMatrixSourceDigestV1` from the module and the registry synopsis lists `--source-digest` and `--capture-cut`. Code was missing them, and the module threw refusal keys (`matrix.capture-*`) that the dev text catalog did not own. | `📸️matrix-source/🟦️.ts` adds the two exact-option recognizers, `processMatrixCaptureRequestV1` (`{}` fresh, `{expectedDigest}` exact, `undefined` otherwise, unscoped/noncanonical/conflicting refused with `matrix.capture-cut-digest`), `readProcessMatrixSourceDigestV1` (in-place `observeCheckoutSourceDigestV1`, same selection as the capture, creates nothing), `publishProcessMatrixWorkerReadinessCommandV1` (fresh issued native invocation, control bounded by readiness `policy.commandMaximumMilliseconds`, then `publishProcessMatrixReadinessV1`). `withFreshProcessMatrixArgumentsV1` now also holds an exact `--capture-cut=<digest>` generation (`expectedDigest`) and resumes with `--source-cut=<digest>`; forwarded authority is refused for every entry; cancellation is one shared helper. Schema: `ProcessMatrixProtocol.workerReadinessFlag` (`--publish-worker-readiness`), typed in `🌱️birth`. Texts en+de: `matrix.capture-requires-fresh-invocation`, `-requires-release`, `-cut-digest`, `-cancelled`, `-hard-watermark`, `-volume-unreadable`. |
| `🌱️birth/🧪️tests/process-matrix.test.ts` (2 tests) | Re-run after the storage duplicate export was removed: the `rootDevPlaygroundRequestV1` test still failed. Schema wrong: `PlaygroundRequest` demanded `sourceCutComponent` for variant `s` with a digest, while the `serveExisting` rule demands it absent and `ProcessMatrixProtocol.browser` plus the matrix renderer use exactly `s react prototype --serve-existing --source-cut=<digest>`. The second test failed because `DevScript` had no `process-matrix` route (the registry owns it). | Schema: component required for `s` + digest only when not `serveExisting`. `DevScript.run` gets the `process-matrix` route that verifies the exact retained Hub and browser launch (`rootDevProcessMatrixLaunchV1`), then refuses with `matrix.execution-unavailable` (en+de). |
| `🗓️scheduler/⚖️placement/🗣️standing` 15-worker evidence | Fixture stale. Note: the standing wording is not schema-owned; it is inline `bilingual(...)` in `🗣️standing/🟦️.ts` (the schema owns only `why.no-room`, which uses the same vocabulary, "capacity ledger ... above the reserve"). The pin clause "g1-m15 excluded by memory: 2531 of 3072 MB" is separate and has its own test (`pin-clause.test.ts`). | Fixture now expects the current line "N MB are free in its capacity ledger above the machine floor, the action needs P MB / ... Kapazitätsbuch über der Maschinenreserve ...". Moving the standing texts into the schema is left open. |

### Remaining, independent

- The `dev process-matrix` acceptance run itself (Hub + browser serve, evidence terminal `retained-process-matrix`) has no local executor: the route verifies the grants and refuses with `matrix.execution-unavailable`.
- The standing reason texts are code-owned, not schema-owned.
