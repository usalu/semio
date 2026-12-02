# Why the Norm publication build reuses 0 Cargo units (2026-11-30)

## Verdict

Two independent causes. Neither is a per-run nonce, a per-run target dir or lane, or a deliberate "no reuse for signed publications" rule.

1. **The "0 reused" counter is wrong (fixed).** The native build runs every compiler call under unit-cache lane `g` (`compilerWrapperEnvironmentV1`, `lane: "g"`). The progress tally read `x/<lane>.jsonl` with `options.environment.SEMIO_UNIT_CACHE_LANE ?? "d"`. The environment never sets that variable, so the tally watched `x/d.jsonl` forever and printed `0 reused` whatever the cache served. Lane `g` today logged 85 `remote-hit` and 85 `broker-replay` events that the counter could not see. The build summary `1723 unit(s)` counts served units too, so it says nothing about reuse.
2. **The real reuse is also low, because the key contract changed between the attempts (not fixed here, by design).** The unit key is made of toolchain, normalized args, source, externs, environment and an output-determinism version. Concurrent sessions edited the key code between attempts:
   - run1 (10:14 to 13:16) logged `determinism:2` in every miss reason.
   - `🔏️key/🟦️.ts` and `🧬️schema/🔣️.json` were rewritten at 12:06 (`outputDeterminism.version` 2 to 3, `-Z threads` forced to 1, so `args`, and through it every `externs`, changed). Run2 logs `determinism:3 threads:1`.
   - `🧭️remap/🟦️.ts` and `📜️script.ts` changed again at 14:28/14:29 (canonical extra-filename, workspace frame, link roots), right as run2 started. The wrapper starts a fresh `script.ts` process per rustc call, so a unit compiled after 14:29 can be keyed differently from one compiled before it, in the same run.
   - Raising the determinism version "retires all earlier entries at once" by design (docstring of `OUTPUT_DETERMINISM_V1`).

## Evidence

- `.cache/b/r/m/u/x/g.jsonl` (events since 09:51): 14216 rows, kinds `miss` 2131, `publish` 2132, `remote-hit` 85, local `hit` 0. 1540 units were published before 13:20 (run1) and 593 misses followed after 13:20 (run2). None of those misses has a key published earlier (0 identical keys), 504 are for crates that run1 had published.
- Miss reasons, run1 vs run2 for the same crate (367 crates): the parts that differ are `args`, `externs`, `determinism` (288), plus `toolchain`/`threads` where host and wasm rows overlap. `source` and `environment` are equal for nearly all, so the sources did not change and nothing run-specific entered `environment`.
- Lookup records for wasm32-wasip2 units (`y/lookups*.jsonl`, lane `g`): `args.remap` is `@@semio-cwd@@=<crate>-<version>` and `⟨cargo-build-dir⟩=/cargo/build-dir`, `roots` is stable per crate, no value contains `/Users`, `.cache`, a temp dir or a 16+ hex run id. The key is already portable across generations.
- `SEMIO_UNIT_CACHE_TRACE_KEYS` was off, so exact per-argument diffs between run1 and run2 are not recorded (run1's lookup rows had rotated out of `y/lookups.1.jsonl`, which starts 14:00). The conclusion on the version bump rests on the miss reasons, which are logged for every miss.
- Run1 itself had 0 hits against the attempts of 11-29 and 08:46. Those events rotated out of `g.jsonl` before inspection, so whether the key contract also moved between those attempts cannot be confirmed from the logs. The key files were touched at 06:29 (`🛰️fleet/📋️manifest`, `🧭️remap` tests) and 06:58 (gc) on 11-30, before run1.
- Disk pressure is not the cause: the GC `units` evictions today are stale build directories of lanes, not store entries; no entry eviction rows (`entries`) were logged today. Volume is 83 % full (6.8 GiB free), worth watching.

## Fix

- `🎟️admission/🟦️.ts`: new `NATIVE_BUILD_UNIT_CACHE_LANE_V1 = "g"`, used by `compilerWrapperEnvironmentV1` instead of the literal.
- `🧩️component-pass/🟦️.ts`: new `nativeBuildUnitReuseTallyV1(environment)`, which reads the lane the compiler chain really runs under; the progress line uses it. After this, the line shows real local and fleet restores.
- Test (language-agnostic law in the module's existing style, `🧩️component-pass/🧪️tests/🟦️.ts`): "the build progress counts the restores of the lane its compiler chain runs under, whatever lane the environment names". It writes `hit`, `remote-hit`, `miss` events to lane `g` and a `hit` to lane `d`, with and without `SEMIO_UNIT_CACHE_LANE` set, and expects `{local:1, fleet:1}`; no cache root gives `undefined`. Passes together with the existing tally test (run with `SEMIO_TEST_ARTIFACT_DIR` set).
- The existing tally test in `🧮️phase-ledger/🧪️tests` already pinned lane `g`, the production caller was the one that disagreed.

## Not fixed, proposal

The key contract is under active, concurrent change (determinism version, canonical extra-filename, workspace frame). Each such edit invalidates every stored unit, and a mid-run edit splits one run across two key contracts. A 3 h wasm32 closure cannot amortize that. Proposed, no behaviour change made here:

1. Freeze the key contract (`🔏️key`, `🧭️remap`, `📜️script.ts`) for the length of a publication build: either bump `outputDeterminism.version` once, when the work lands, or run the build from a frozen checkout snapshot (the code already has `checkoutSnapshotRootOfV1`) that also carries the wrapper script.
2. Start run3 only after the 14:29 edits settle. Run2's published entries are only reusable if its own keys were produced under one contract, which the timestamps do not guarantee.
3. Set `SEMIO_UNIT_CACHE_TRACE_KEYS=1` for the next run; then `churnReportV1` over the lane-`g` lookups gives the exact differing components if reuse is still 0 after the contract settles.
4. Publication provenance does not require recompiling: reuse is not disabled for signed publications in this path (`SEMIO_UNIT_CACHE` is only `off` when set explicitly; the wrapper chain is on in both runs).

## Changed files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/♻️replay/🟦️.ts` (asserts the constant equals the wrapper's lane; its fleet-tier test fails here because the ambient `SEMIO_FLEET_*` environment wins over the test endpoint, independent of this change)
