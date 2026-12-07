ready to land: /Users/ueli/semio-wave-sp/1206/JH1e/stage (queued as JH1e, before SI1g)

# JH1e - restage of JH1d (refused in B194547)

Root cause: JH1d carried whole-file copies of the operations catalog, help fixture and operation-name schema from the 12/04 tree. Live had since gained `cache gc --resource`, `test-rust`, `--queued-since` etc., so in the batch the cache-gc subcommand lost `--resource` and "a subcommand lists only the options it reads..." went red (green on live, caused by the stage).
Fix: the stage's change is right, the test is right. Re-merged (git merge-file against current live) the 8 drifted files: operations catalog.json, help fixture, operations schema, door.json, door/🟦️.ts, entrypoint fixture + schema, build-surface.json. The only hand-resolved hunks were the `--json` operations list and the OperationName enum, now live's list plus `job` (live's `test-rust` kept). Bases rewritten to current live, id JH1e, 8 new files unchanged.

Proof (overlay of live + stage, nice 15 under proof-slot):
- tsc restricted to the 10 stage files: no error in JH1 files (4 errors elsewhere in the overlay: host-capacity, onGrowthRevoked, vitest typing; not ours).
- cache gc flags equal the scoping fixture again; every scoped subcommand row checked against the stage catalog: only `capacity run --queued-since` differs, identically on live.
- Tests (operations, door, startup law, profile, job 12 + cross-process 5, entrypoint, build-surface): the 7 red tests fail identically on live (help snapshot lacks test-rust, noteCount 57 vs 58, capacity run flags, door help/leases, capacity-stale x2, startup heavy groups + traced closure, Cargo contract, build-surface oracle); none is caused by the stage. Job cross-process test failed once under load 100+ (status without agent) and passed 2 of 2 on rerun; the supervisor is spawned before job.json is written in startJobV1, a latent ordering hazard worth a follow-up.
- Precheck (300): JH1e OK, SI1g OK on top of JH1e (no restage needed). JH2a7 (after JH1e) prints `no-base:🧫️fixtures`, not touched by this lane.

Queue: JH1e inserted as line 1 (no after); SI1g after JH1e; every other `after` naming JH1d (JH2a7) now names JH1e. One atomic write.
