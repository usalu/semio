ready to land: /Users/ueli/semio-wave-sp/1203/P1/stage (requeued as P1b after U1c; first refusal was a stale test literal, fixed)

# P1 (1203): process and build tables to three CI shards

## Evidence (a, not b)
The ci-report test "the shards partition every table ..." sums the DECLARED `budgetMs` of every suite in the route table (greedy longest-first cut, equal to the Python oracle). It reads no measured duration, so host load (90-150) cannot inflate it. The sum of the process table grew past what two shards of 180 min hold: 85 suites, 362.7 min, so 181.4 / 181.2 per shard. Not a measurement problem; no limit was raised.

The build table is also over: 2 shards give 185.2 / 185.0. The test stopped at the first table (process) and would have gone red on build next. The caching table (3 shards, 152.5) is fine.

Shard cut with the live tables (greedy, same algorithm as `ciShardSuitesV1`):
- process 3 shards: 121.0 / 120.9 / 120.8 min (4 shards: 90.8)
- build 3 shards: 125.0 / 125.0 / 120.2 min
- caching stays 3: 152.5 / 152.2 / 152.2
Headroom is about 55-60 min per shard against the 180 min budget (the job timeout is 350).

## Stage (4 files, all disjoint from U1/U1b/U3)
- ci-report `🗂️suites/🔣️.json`: process shards 2 to 3, build shards 2 to 3 (schema-first policy).
- `.github/workflows/build-system.yml`: `devcontainer-suites` matrix (process 3) and `suites` matrix (process and build 3 per OS, 27 rows), as the workflow law requires matrix == policy.
- ci-report `🗂️suites/🧪️tests/🔀️workflow/🟦️.ts`: row count per OS derived from the policy (was a literal `Array(7)`).
- ci-report `🗂️suites/🧪️tests/🟦️.ts`: process shard literals `1,2` / `process:1/2` follow the new count (`1,3`, `process:1/3`, `process-1of3`).

## Proof (overlay live + stage, bun --timeout 120000)
The shard-partition test, the workflow-law test and all other ci-report tests pass. Two ci-report tests stay red only because the overlay was built before U1b landed: "suites without a test target" (process: cargo-assertion-custody) and "a plan names ..." (same unrouted suite). Both are fixed by U1/U1b (routing), not by this stage.

## Other live reds from today's land logs (not U1b/U6/T1), checked on the live tree via overlay
The land logs record these as "red on the live tree too". Re-run on a live+stage overlay (stage does not touch them):
1. `caching/.../nx/graph/tests`: 33 of 47 fail. Root: the first test ("reenters a genuine pool writer") reaches `.cache/b/l/m/data/<hash>.sqlite` of the checkout through `settleConsumers` (opening/store) to `acquireOrderedQueuedResourceLease`, and the leases fence (`requireMaterializedPathV1`) refuses "A test reached the live repository store ... give it a private repository workspace". The rest cascade ("(unnamed)" and every later test). A runtime test-isolation fix in the store/lease owner; not small. 24 land logs.
2. `build/inputs/tests`: "live inference bootstrap publishes the same closed project helper exports at cold and revised loads", row `cold-workspace`: the actual `projectWithDefaults` throws `Complete project input helper export required: cargoManifestInputV1` (thrown by `captureProjectInputsV1`, bootstrap), so `accepted` is false where the fixture says true. `project-assembly` now calls `loaded.cargoManifestInputV1(nativeRoot)` unconditionally (line 361); the test sandbox facade does not provide the export through the same capture. Needs a change in either the test's sandbox (stub the capture) or the fixture; ~17 land logs.
3. `build/caller/tests/birth`: 5 fail (closed Nx child data, same Original preparation phases, compiler pressure recovery, parser source progress paced, unnamed). Same family as 1 (Original process admission closed - first failure: ...), cascading from the first admission fault.
4. `caching/bootstrap/dependencies/storage/tests/reading`: 3 fail in H413e (`isToolsSetupAllV1 is not defined` thrown inside the extracted owner source: an identifier that the extracted-function harness does not carry). Not re-run to a verdict here (the run produced no result before cleanup).
5. Single-test reds seen once or twice and not re-run: genuine-birth harness, capped-files ceiling law, literal-deadlines ratchet, sandbox concurrency ledger, backends "neutral files never name a backend", fleet 16 GB image bytes, coordinator oracle malformed observation, retention registry, Cargo profile consumption, component-pass (feature unification, cancellation, jobs, streaming), runtime discovery. These are in the land-baseline `live-reds.json` of the train; each needs its own owner.

None of 1-5 is a small disjoint fix; I did not stage them. 1+3 are one cause (test isolation / admission fence) and should be one lane (owner of `opening/store` + leases fence); 2 is a short lane (facade sandbox).

## Cleanup
Overlay `~/.l/3f08/boot-P1` removed, logs removed, no processes left. Queue: `P1 /Users/ueli/semio-wave-sp/1203/P1/stage U1b`.
