ready to land: hold-and-wait clash resolved in JH2a5 (queued after H461f); head-yield import fixed in HR2b4c; precheck OK for H461f, JH2a5, JH2b4, JH2c, HR2b4c, HR2e, MM1g-a4. Other chain reds remain (see Open).

# FX10 (12/05): H461f versus JH2a4 hold-and-wait clash

## Decision
H461f's grow-or-wait table is right; the old test encoded the pre-H461 contract. JH2a4 did not add that test: it is a live test that JH2a4 only extends.
- A request above what an idle machine gives ((total - floor) x budget) can never be admitted: refused at once, with the numbers, by the existing `memoryNeverFits` check. The wait is never unbounded.
- A request that an idle machine carries but this host gives out too little for right now is not refused on raw availability (MM1: raw versus reclaimable). It waits with typed `[capacity]` lines, ends at the table's 120 s bound (`exclusive`, then `alone`), and a cancel ends it. Every wait has a provable exit.
- H461f is held by RS46 (`HOLD-RS46`, stage dir already edited to H461g by them), so it was not touched.

## Changes
- JH2a4 -> JH2a5 (`W`-independent stage dir `/Users/ueli/semio-wave-sp/1204/JH2/a/stage`): hold-and-wait gate test rewritten. Test 1: need 16384 MB on a 16 GB host is refused at once, en "can ever be given out", de "höchstens". New test 2: need 6004 MB with 5660 MB reachable is neither refused nor admitted within 3x the unreachable time and writes a bilingual typed `[capacity]` line; cancel ends it. Queue: JH2a5 now has `H461f` in `after` (the new test needs the table). Rewritten in `after` of JH2b4, JH2c, MM1g-a4. No other queued stage holds this path.
- HR2b4b -> HR2b4c: `🪑️head-yield` test imported `hostReservationEndMillisecondsV1` from the barrel; HR2b2d moved it to the law leaf, so the test failed to load. Import now from `⚖️law`. Rewritten in `after` of HR2e, MM1g-a4, MM1h2c. 15 files.

## Proof (one union overlay `~/.l-FX10`, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun, `--timeout 120000`, pinned python 3.14.4)
- hold-and-wait gate: 5 pass, 0 fail (5 consecutive runs, plus 12 more with the error printed); the one early failure was during a system-wide ENFILE episode.
- head-yield: 4 pass.
- host-capacity, every test file one process each (126 files): the chain adds no red in gate, decision, law, phases, exclusive-key, reservation-scope, blockers, handover, cargo-grant, lend, ancestors, upgrade, quiet. Live-red and unchanged: warden (8 on live, 6 now), swap-churn, followup, orphan, estimates, lend/gate, lock-command, foreign-row.
- Stage-restricted tsc (93 host-capacity `.ts` files, union overlay): 0 errors in non-test host-capacity code. Remaining host-capacity errors are test typing: exclusive-key 11/29, in-place-growth 25 and head-yield 34 (files identical to live apart from the import), liveness test 114 (OwnerVerdictV1, N2/A1) and tests root line 47 (`DeferredReliefV1`, from H445A0j/MM1g-a4). 5 more errors elsewhere not counted.
- Precheck (candidate queue, then the written queue): OK for all lines named above. Not OK, not mine: SA1g, N3e (help), F2*, RT1e, FX5b.

## Open (chain reds that are not this clash, each fails with the chain and passes on live)
- H445A0j typed wait wording ("waits on run", no "waiting"/"wartet" wording) versus live tests not updated by any stage: `💿️leaked-images` (3), `🪧️wait-notice` (2), `🛤️lanes/🧪️tests` text test ("has no room" vs "waits for room"). Owner: H445A0j/A0 lane.
- `🔐️ledger-update.test.ts`: a ledger row of a live owner with an old heartbeat is reclaimed ([] instead of [6144]); N2e/A1g liveness semantics. Owner: N2/A1.
- Flaky under load 55+ (not chain): `🔬️footprint` macOS footprint test, `🛤️lanes` python-binding case when `SEMIO_TEST_PYTHON_BINARY` is unset.
- The overlay holds only the chain plus ancestors; stage sync accepts 512 paths, so 226 files were copied straight into the overlay (inside `~/.l-FX10`, never live). Live was not touched; the head-yield and hold-and-wait live bases still match their recorded hashes.
- Not run: Rust compile, Windows, Linux, `repo land check`.
