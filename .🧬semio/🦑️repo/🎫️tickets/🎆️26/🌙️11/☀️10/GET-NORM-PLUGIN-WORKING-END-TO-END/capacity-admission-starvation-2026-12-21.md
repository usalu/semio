# Capacity admission starvation, fix of 2026-12-21

## Root cause
No double count. A refusal is the exact sum of stacked terms: spare = available - pressure charge (compressor credit taken back, swap above tolerance) - light lane - floor - unrealized (reserved but not yet resident). Live snapshot: 6117 - 783 - 333 - 3276 - 1676 = 49 MB, so no 768 MB test-file run fit.
Three causes stacked:
1. The 20 percent floor (3276 MB of 16 GB) was far above what the warden needs.
2. A grant that was never measured (`observedMegabytes` null for 5200 s, a cargo check, reserved 1676..2487 MB, unit peak 4881) kept its WHOLE reservation as "not yet resident" for ever. The memory it really holds is already out of the sampled available memory, so it was counted twice. The policy already bounded its committed charge after `memory.unobserved.afterMilliseconds` (300 s) but the unrealized term and the reservation of the observed-room evaluation ignored that bound.
3. A Rust/TS twin mismatch: the TS sampler credits half the compressor pages on every platform, Rust skipped darwin, while admission takes the credit back on all of them.

## Fix (both twins, shared vectors)
- Policy: `hostCapacity.memory.floorBasisPoints` 2000 -> 1500 (2457 MB on 16 GB); the warden memory-low line default follows (`🛡️warden/🧬️schema/🔣️.json`, 1500).
- Unrealized charge of a grant never measured after the unobserved bound is capped by that bound (`max(keepMegabytes, keepBasisPoints)`), no unit-peak floor, committed charge keeps it (`📏️decision/🟦️.ts` `unrealizedOf`, `📏️decision/💳️charge/🦀️.rs` `unrealized`). A measured grant, a young grant and `footprintUnknown` are unchanged.
- Compressor credit: one rule in both twins, the sampler adds it if and only if admission takes it back (Rust sampler no longer skips darwin). Shared vectors `🧪️tests/📡️sampling/compressor.json`, test `🧪️tests/💳️pressure-charge/🦀️.rs` `admission_takes_back_exactly_the_credit_the_sampler_gives_on_every_platform`.
- Tooling publication (the repair path of stale tooling, class `tooling`, already heads and outranks the line): it may now also spend the floor down to `floorMinimumMegabytes` (921 MB of it on 16 GB), never beyond, never under critical pressure (`freeObserved` in TS, `tooling_reserve` in `🎫️queue/🦀️.rs`).
- Genuine pressure stays: pressure-critical, swap and a real memory shortfall still refuse (vectors below).

## Vectors
- `🧪️tests/🧮️starvation-snapshot/{🔣️.json,🟦️.ts,🦀️.rs}` (new): the live snapshot (768 MB test-file run admitted, 2048 MB waits, critical pressure waits, worked swap waits, 1024 MB batch waits where tooling is admitted, tooling at 4200 MB available waits, tooling under critical pressure waits), SQLite arithmetic of the spare and of the bounded unrealized charge.
- Re-baselined for floor 1500 (values, Python oracles regenerated, no compat): unit-peak, progress, scaling, retained-bound, elastic-largest-fit, small-queries, service-rebuild, scheduler-room, spare-arithmetic, warden collector-memory and memory-safety. Tests that pin the authored 2000 floor use `authoredFloorBasisPoints` (small-request, lane-loan, loan-hold, TS and Rust).

## Results
- TS (bun, direct, repo test-file exits 75 on the sealed-closure blocker): full sweep of 294 test files, failure set identical to the pre-change baseline (28 files, other agents' in-flight work: accounted-grants, physical-charges, light-lane, persistent-holder, allowance-backfill and so on); every file I touched passes.
- Rust (`repo cargo ... test -p semio-framework-capacity-decision -p semio-framework-capacity-sampling`, run 20261221T220252896Z-97770-gdhucu, exit 101): `starvation-snapshot`, `pressure-charge`, `unit-peak`, sampling and all re-baselined twins pass; the only failures are `allowance`, `light-lane`, `persistent-holder` and lib `physical_charges_preserve_the_decision...`, the same files that fail in TS at baseline (other agents' work).
- Earlier runs: 20261221T205337109Z-63411-lsr1xy (TS, exit 75), 20261221T210002783Z-78687-9p3i0n (Rust, exit 101, unrelated).
- Live queue: before (floor 3276) 10+ waiters for 30 min to 2 h; after floor 1500 live: 5 running, 6 waiting, 2507 MB spare, waiters starting in about 450 s. The running repo binary is sealed, so the unrealized cap and the tooling reserve take effect after the next seal promotion.

## Cargo observation
`observeTreeMegabytesV1(pid)` measures a cargo tree correctly (421 MB for the live cargo check, sum over the whole process tree), so a grant whose heartbeat never publishes is no longer charged more than the unobserved bound after 5 minutes; with the cap the missing publication cannot starve the queue. The holder-side publication for Rust-held cargo grants is not changed here.

## Follow-up 2026-12-22: idle resident services and cache dry run

### Root causes
- 16 `dev mcp stdio os` services each booked 691 MB and measured 235..283 MB. A retained `interactive-service` only settled through `serving` (needs `servingSinceMs`, which an MCP server never declares) or `idle` (needs under 40 % of the reservation; 283 MB is 41 %, and 10 min). About 7 GB counted as reserved but not resident.
- `repo cache gc --dry-run` was admitted as operation `maintenance` (interactive, prerequisite: ahead of the whole queue) and sized like a learned maintenance run.

### Fix (TypeScript and Rust)
- `memory.serving` is now `{afterMilliseconds, matureAfterMilliseconds 300000, marginMegabytes 256}`: a measured retained service is charged footprint + margin (at most its reservation) 60 s after `servingSinceMs`, else 5 min after admission or resume; it grows again with each heartbeat. The matured copies of one label share one margin (`sharedServingMegabytesV1`, Rust `service_copies`), so 16 copies reserve 256 MB beyond what they hold, not 16 times.
- A dry run of `cache gc` / `remote-cache gc` is operation `inspection` (new: 768 MB, min 640, batch, no prerequisite), sized by its own measured peak.
- Vectors: `🧪️tests/🧮️starvation-snapshot` (16 services at 691/235, 6963 MB available: 1024 MB admitted; critical pressure and a real shortfall refuse; SQLite arithmetic; Rust twin), `🧗️ladder` serving rows and Python oracle, one dry-run ask row.

## Follow-up 2026-12-22 (night): integer refusal, policy shape, 1 MB unit grants, lane wait, reclaim

### `Closed host capacity Grant required: /reservedMegabytes must be integer`
- Caused by this change set: `memory.serving` keys were replaced in the live `policy.json` in one edit step and `📏️decision/🟦️.ts` in a later one. Code of the former form with the new keys computes `ceil(observed * undefined)` = NaN (reproduced with the HEAD decision module). How exactly the failing runs of 02:12 got the two forms together is inferred (a window in the live tree), not observed.
- Second, independent fraction path reproduced by the new vector: a `shrunk` booking took fractional free memory (1099.7 MB). Charges are now whole (`ceil`), bookings `floor`; both twins.
- The charge refuses a serving rule of another shape (bilingual `definitionRequired`, TS; rule not applied, Rust); the closed Policy schema already refuses it at the reader.
- The former keys are back beside the new ones (schema allows them). The installed Rust binary ignores a policy it cannot admit and uses its embedded copy (`📜️contract/🦀️.rs` `of`/`served`), so no live policy change of this set is active for Rust until the new binary is installed. Remove the former keys only together with a binary built after their removal.

### Unit refused with 1 MB grant
- Offload booking = orchestrator + one 112 MB wrapper per job; the local compile units got `grant - orchestrator - wrappers` = 0, clamped to 1 (1248 = 352 + 8 x 112). Every local unit then asked for growth and was refused after the 120 s compiler-queue bound (exit 75).
- Fix: `offload.localCompilerMegabytes` = 512 is booked and kept out of the wrapper jobs (`cargo-grant`, `📏️decision/🧭️run/policy.rs`, `🧰️tools/🏃️run`), vectors and Python oracle updated.
- Open: growth of a running build is not ranked ahead of new admissions, and the 120 s bound is unchanged.

### Lane and memory order
- `repo cargo` waiting for a lane now declares a wait marker under the surrounding grant, so a `capacity run` lends the reservation back (`🛤️session/🦀️.rs` `WaitDeclaration`), holder-lend vectors added.

### Lane image reclaim
- `reclaimIdleLaneImagesForHostFreeV1` used a lower floor and want than lane birth; it now uses the larger keep floor and the birth requirement (`laneBirthRequirementV1`). The Rust twin has no reclaim at all.

### Verification
- TS: starvation-snapshot, ladder, service-first, footprint, unit-peak, holder-lend, offload-grant pass; birth-reclaim suites: see the failures listed in the session report.
- Rust: NOT compiled by this session (the scoped cargo run never got a lane: host-free).

## Follow-up 2026-12-22 (morning): second build

### Temporary failure after 120 s
The bound exists so that a build waiting with unit locks cannot hold up runs that wait for its lane. Lanes are exclusive per Cargo process, so those runs are the only lock waiters, and they were not observable. New: a run waiting for a busy lane leaves `u/k/lane-<id>.wanted.<pid>`; a waiting build ends temporarily only if such a marker of a live process exists. A new binary announces the markers with `SEMIO_LANE_WANTED=marked`; without it the old rule holds. TypeScript (unit cache slot and alone waits) done: `⏳️admit/🟦️.ts`, vectors `unit-cache/🧪️tests/⏳️tempfail-wanted/`. Rust (markers, env, scheduler bound 120 s wanted / 300 s not wanted) is in `capacity-second-build-rust.patch`, rustfmt-parsed, NOT compiled. The growth wait limit is unchanged: it breaks cycles of builds waiting for each other's memory.

### Starting grant
The local units of an offloaded build now start with the learned peak of the selected packages, at least 512 MB, at most 2048 MB. TypeScript (tool runs) done and tested; Rust (`repo cargo`) in the patch, NOT compiled. Larger bookings can wait longer for admission.

### Growth ahead of new admissions: not changed
Growth already sorts first. It is held only when the build started after a head of line that has waited 300 s or more (`growthOfGrantAfter`). That hold is an explicit tested contract (`⚖️head-growth`, `🌊️growth-starvation`, against a 3429 s starvation). A bypass budget broke both and was reverted. The cost of the hold: if the head cannot start before that newer build ends, both wait until the growth limit ends the newer one. Decision needed to rewrite the contract.

### Not fixed
The message "needs more memory than this machine carries and waits for a larger one" is printed for units that only waited long.
