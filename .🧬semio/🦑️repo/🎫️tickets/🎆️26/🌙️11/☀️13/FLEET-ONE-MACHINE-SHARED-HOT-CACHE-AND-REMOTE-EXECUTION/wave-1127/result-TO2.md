ready to land: /Users/ueli/semio-wave-sp/1203/TO2/stage

# TO2 (wave 1203): test children are bounded and named; stub workspaces need no Cargo run

Depends on `U1c`. Files: `🎰️jobserver/🧪️tests/{🦀️probe,🚦️pool,⏱️bounded}`, `component-pass/🧪️tests/🎭️stub/{🟦️.ts,🧱️workspace}`.

## (1) H488: the 600 s "hang" (`🚦️pool` test "a shimmed build script sees the same pool ...")
- It is not an H488 file: the import graph selected the live test. It runs 9 real Cargo builds (3 job counts x plain, shim on a miss, shim from cache), each booting a sealed bun for every wrapped rustc and build script, with a plain `spawnSync(cargo)` and no timeout. `spawnSync` blocks the event loop, so the declared 600000 ms test budget cannot fire while a child runs: the test sat until the runner's "killed 1 dangling process" (status null, 600 s, last output `POOL 1 NUM_JOBS 2`, i.e. stuck inside the -j2 build).
- Measured here (load 90-110, nice 10): the same test needs 279 s on Cargo 1.94 (about 30 s per build, so capacity/load, not a proven deadlock) and runs two further, separate faults, see below. I could not reproduce a deadlock; I do not claim one.
- Fix (root cause = unbounded, event-loop-blocking children): `boundedRunV1` (async, own process group, SIGKILL of the whole group at `BOUNDED_RUN_MILLISECONDS_V1` = 150 s, grace 200 ms, descendants that outlive their parent and keep the pipes are killed) and `boundedRunFailureV1` (en/de text: which run, what ended it, stderr tail). The pool test (both Cargo tests) and `cargoWithRegistryV1` and the python/stand-in spawns now use it, test budgets are derived from the bound (9 or 10 runs x 150 s + 60 s). A hang is now a failure naming the run (`first2 (-j2) did not finish within 150000 ms ...`) inside the declared budget.
- Tests: `⏱️bounded/🟦️.ts` (3 pass): hanging child killed at the bound; descendant holding the pipes does not delay the answer; normal status/output untouched; en/de text. Oracle: an independent Python reading of the process table proves the grandchild is gone.

### Found, not fixed (product behaviour, not load)
- Cargo 1.94: `-j1` shim on a miss sees no pool (`-1 1`), plain Cargo sees an empty one (`0 1`).
- Nightly 2026-07-20: `-j4` shim on a miss sees no pool (`-1 4`), plain `3 4`.
Both fail in the first assertion once the builds finish; they are version-dependent stand-in/jobserver gaps for the owner of `🎰️jobserver` (a hung run could never show them).
- Orphan: a detached `bun .../sealed/.../script.ts --semio-unit-cache...` daemon (stdio /dev/null, ppid 1) outlives the cargo run; I killed mine by pid.

## (2) H481b: five 60-120 s component-pass tests
- The children are already fixture children (stub Cargo and job scripts sleeping 15-200 ms). The time is: real `cargo generate-lockfile` per `stubWorkspace`, the real fixed platform image (`withLawStorageV1`), real host-capacity admission and `rustc` for the `consumed` modes, all competing for the load with a 120 s control deadline ("Original native build deadline exhausted" at 110-114 s, in all 11 slow tests). The tests need the runner's parent invocation, so they cannot run bare.
- Fixed here (cheap, exact): the Cargo run per stub workspace is gone. `🧱️workspace/🟦️.ts` writes manifests, sources and a hand-written `Cargo.lock`. Oracle `🧱️workspace/🧪️tests/🟦️.ts` (3 pass on Cargo 1.94 and nightly): the lock is byte-equal to Cargo's own `generate-lockfile --offline`, and `metadata --locked --offline` accepts it.
- Not fixed (needs an owner decision): replacing the real image and the real capacity admission by a test-private grant. That is the dominant cost and it is by design an enforced-storage law; it is not hermetic-able without changing what the law proves. Load-case judging is covered by TO1's gate rule.

## Top 10 test durations over 30 s in `T/🗑️generated/H403/land-*.txt` (max per test over all logs; 35 tests exceed 30 s)
| s | log | test |
|---|---|---|
| 901.9 | H479b | real build over wasm32-wasip2 components (component-pass/🦀️real), real rustc |
| 600.0 | H488 | shimmed build script pool (fixed above: bounded and named) |
| 300.1 | H421bc | sandbox concurrency law (timed out) |
| 256.1 | H398d | selected Rust graph producer persists original descriptors (units, real Cargo) |
| 166.3 | H457 | physical generator and native producers survive complete project admission (real tree walk) |
| 135.2 | H440d | harness runs a file beneath the declared genuine birth |
| 125.4 | H398c | Cargo unit materialization compiles a renamed dependency (real Cargo) |
| 120.3 | H479b | feature-unification: component libraries share one Cargo type identity (real Cargo) |
| 120.0 | H481b | component jobs: workspaces of one wasm lane overlap (timed out) |
| 120.0 | H481b | cancellation: unit graph compilation stops its metadata child (timed out) |
Next: 114.6/114.5/113.2/111.9 (component-pass jobs/streaming), 104 (H384d test-file rule walk of the whole checkout), 73.5 (U3 typecheck, fixed by TO1), 58.7 (H456 sqlite ledger). Cheap to make hermetic: only the stub lock (done); the rest use real Cargo/rustc/images on purpose or walk the real tree (H457, H384d: candidates for fixtures like TO1's).

## Proof
bun, nice 10, load 90-110: `⏱️bounded` 3 pass; `🧱️workspace` 3 pass (two toolchains); syntax check of all four staged TS files ok. Not run: the staged pool test and the component-pass tests (live-tree imports / runner envelope; load), stage typecheck, `repo land check`. Overlays and my orphan pids are cleaned.
