# GC versus an active build: why the cargo build dir vanished mid-build (2026-11-30)

## What deleted the files

The `invoked.timestamp` failures of the wgpu reveal runs (`indexmap/4fca74518f80ac0d`, `cpufeatures/05b1f42d67a988db`, both below `.cache/b/r/m/u/l/d/b/debug/build/<crate>/<hash>/fingerprint/`) are the stale build unit collector, `collectUnitsV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts`), reached through `repo cache gc` (the `cargo-store` area routes to `collectRustImageV1`, not to the CAS collector) and through the background collector of the image (`gc.log`, `collectGarbageSingleFlightV1`, the `units.stamp` pass). Not the `--idle` compaction, not the lane collector (the default lane `d` is `policy.pool.reserved`, never listed or removed as a lane), not `cargo units remove` (a manual command), not the CAS retention pass.

The build was a native `cargo` (the wave rules' fallback, `wgpu-reveal-cargo.sh`: `cargo test ...` with `CARGO_TARGET_DIR` set only). `.cargo/config.toml` still names `build-dir = .cache/b/r/m/u/l/d/b`, the static default lane `d`, so the build compiled in the shared default lane without any claim:

- no profile build lease (only `repo cargo` / the capacity launcher take `semio.cargo.build-lease/v1`),
- no lane marker (`enterLaneV1` runs for pool lanes, never for the reserved lane `d`),
- the per-unit `.lock` is taken by cargo only when a unit's job starts (`fine-grain-locking`), so a unit that is planned but queued behind 300 others is unlocked for minutes to hours.

The collector therefore saw an idle profile: it took the free exclusive build lease, planned every unit idle for at least the 30 minute minimum age (pressure removal, `needBytes` above zero, the host was at memory/disk pressure) and removed them. Cargo had already prepared the existing unit directories when it planned the build (re-using an old hash directory of a dirty unit touches nothing in it), so the job that started later failed on `fingerprint/invoked.timestamp: No such file or directory`.

Live proof on this host while writing: the native `cargo test -p semio-s-artifact-sourcing-curation-editor-tests` (pid 57658) held `l/d/b/debug/.cargo-build-lock` (lsof: fd 7u; a non-blocking exclusive `flock` of that file answered "held"), took no lease (the lease directory holds only the `l/d` + `debug` resource, taken by probes) and had no lane marker.

## The gaps (all four fixed)

1. A build that took neither lease nor lane marker was invisible. The one signal every launcher shares, Cargo's own build-directory lock (`.cargo-build-lock`, `.cargo-lock` in the old layout) held for as long as any build compiles in the profile, was never read.
2. Even a leased profile lost units: the collector kept only the newest two variants per crate and units used within 6 h (`unitsCoveredV1`, `activeBuildMilliseconds`). A dirty unit a build re-uses is old, not among the newest two and untouched until its job starts, so it was planned for removal under a build that holds the lease.
3. Check-then-delete: the removal re-took the lease with a non-waiting try and, when it answered `busy` (a build arrived since the plan), went on removing the rows planned for an idle profile. The lease was also not held jointly with cargo's own lock, so a native cargo starting during the removal was not excluded.
4. The same pattern in the two sibling collectors: `pruneLaneUnitsV1` (before a build enters a lane) probed only the lane marker and `collectStaleTargetsV1` checked `targetHeldV1` and then removed without holding anything.

The CAS rule "never remove an object that is pinned, leased, linked by a workspace or too young" does not apply to the cargo lanes: they are not CAS objects, `repo cache gc` hands the `cargo-store` area to the Rust image collectors above, which have their own holder logic (`buildHolderLiveV1`). The `too young` part exists there as `minimumAgeMilliseconds` (30 min) and the per-unit recency re-check, and it was sound; the holder part had gaps 1 to 4.

## Fix

- `🧱️units/🟦️.ts`: `holdProfileCompilersV1(profile, lock)` takes without waiting the compiler's build-directory locks of a profile (`policy.compilerLocks`), `held` while a compiler holds one, else the locks stay taken by the collector until released. `measureUnitsV1` marks every unit of a profile a compiler holds as held (`compiler` evidence). `unitsCoveredV1` and `activeBuildMilliseconds` are removed: every unit of a profile an active build compiles in (lane marker, build lease or cargo's own lock) is held, however old. `collectUnitsV1` removes a profile's units only while holding its exclusive build lease and its build-directory locks together (both non-waiting; busy since the plan: skip the whole profile and count its units as held), releases both after the last unit, and re-checks the full `unitUsedMsV1` of a unit under its own lock before removing it (too-young and touched-since-measured stay). The check is the exclusion: a compiler that starts meanwhile queues on the lease or blocks on cargo's own lock.
- `🫀️holder/🟦️.ts`: evidence gains `compiler`, one predicate for every collector.
- `🪦️lane-units/🟦️.ts`: `pruneLaneUnitsV1` answers `held` while a compiler holds any profile of the lane and keeps the profile locks taken while units go.
- `🎯️targets/🟦️.ts`: `holdTargetV1` (new) takes the locks of a target for the whole removal; policy `lockNames` now names both cargo locks.
- Schemas: `🧱️units/🧬️schema/🔣️.json` (policy `compilerLocks`, `activeBuildMilliseconds` and the `Cover` definition removed, `busyProfile` text en/de), `🎯️targets/🧬️schema/🔣️.json` (`lockNames`).
- Consequence (intended): a profile that is compiled in is never reclaimed from while any build runs in it; its units are reclaimed by the first collection after the last build released. Pool lanes and incremental/temporary collectors still free space meanwhile.

## Tests

Language-agnostic scenario fixture and laws (new), `🧱️units/🧪️tests/🛡️active-build/`:
- `🧫️fixtures/🔣️.json` + `🧬️schema/🔣️.json`: 8 scenarios, each with units at given ages, a holder per phase (native cargo lock, build lease, entered lane, none, also appearing after the plan) and the exact set of units a maximum-pressure collection removes. Ends of every scenario: released, the old units go, the unit younger than the minimum age stays.
- `🐍️.py`: independent Python oracle of the fixture (reads the policy file).
- `🟦️.ts`: closed-fixture law, oracle-equals-fixture law, the real-lock law (native holder = a python child holding a shared `flock` on `.cargo-build-lock`, build lease = the real shared resource lease, lane = a live marker; race phases hook the second look the collector takes), an exclusion law (while a unit goes the collector holds the build-directory lock) and a lane-prune law.
- Updated: `🧱️units/🧪️tests/🟦️.ts` (cover law and `mtime-on-use` law removed, leased-profile laws now expect nothing removed), its fixture (`covers` removed) and `🐍️.py` (cover mode removed), `🫀️holder/🧪️tests/🟦️.ts` + `🐍️.py` (`compiler` evidence), `🎯️targets/🧪️tests/🟦️.ts`.

## Runs (pass / fail)

`repo capacity run ... repo test-file` for the new law was queued behind the host (1536 MB and a 400 MB retry waited 25 and 13 minutes behind a 4500 MB head of line, memory critical); after more than 10 minutes the tiny bun runs went directly (`bun test`, no cargo, no compile; the new law needs under 100 MB), the queued grants may still start the same file later and only rewrite `🗑️generated/gc-safety-active*.log`. Direct runs from the gc crate dir:

- `🧱️units/🧪️tests/🛡️active-build/🟦️.ts` (new): 5 pass, 0 fail (closed fixture, oracle equals fixture, 8 scenarios with real locks incl. the three race phases, exclusion, lane prune).
- `🧱️units/🧪️tests/🟦️.ts` (existing, updated): 19 pass, 0 fail (includes the real cargo build in a live lane).
- `🫀️holder`, `🎯️targets`, `🪦️lane-units` tests: 11 pass, 0 fail (the lane-units tests first failed because their lock mocks answered every path, now only unit locks).
- every other test file below `🧹️gc` (auto-reclaim, incremental, headroom, fill, admissions, temporaries, runs, supersession, ballast, schedule, the unit-cache gc suites): 108 pass, 0 fail.
- Not run against the unfixed code; before the fix the first phase of the first scenario removes the units of the profile a native compiler holds (nothing read that lock).

## Wasm needed

No (repo tooling only).

## Open items

- A native `cargo` still bypasses the capacity grant and lease queue by design; it is now only protected through its own lock, which is held for the compile, not between two cargo invocations.
- The `--idle` compaction (detach/attach of the image) was not involved here; it takes the image lease and is unchanged.
- The wgpu reveal agent can rerun `wgpu-reveal-shell.sh` once this is on the host (the sealed collector binary in `u/sealed/` must be rebuilt by the next `repo` start to pick the fix up).
