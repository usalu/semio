# Lane FM: one "available memory" reader, no pool sized from `freemem()`

## Done
- The reader already existed: `hostAvailableBytesV1` (host-capacity sampling, `📡️sampling/🟦️.ts`). macOS = free + max(inactive+speculative, file-backed+purgeable) + policy share of compressor (the very reduction of the capacity gate and warden), Linux = `MemAvailable` bounded by cgroups, Windows = native memory port, 5 s cache, undefined when unreadable. Schema: `host-capacity/🧬️schema`. Rust twin already present for the capacity facts (`sampling/🍎️darwin`, `🐧️linux`, `profile`, cargo broker `host_available_bytes`, compile-admission memory): none sizes from free pages, so no Rust change (no INSTALL REQUEST FM).
- Added `hostAvailableOrFreeBytesV1()` (same file): the reader, or `os.freemem()` where no source reads; the single call for pool / chunk / job-count sizing.
- Replaced every pool-sizing/admission `freemem()`:
  - walk-farm `🟨️.mjs`: GW's local vm_stat reader (`availableBytesOfVmStatV1`, `availableMemoryBytesV1`) removed, capacity source now `hostAvailableOrFreeBytesV1`.
  - owner-pool runner `defaultOwnerPoolCapacityV1`.
  - test-file needs (`memory-headroom` rule), broken shard (`freeMegabytes`), sealed promote (`stageParallelV1` default), checkout-test worker (`rustJobsV1`), native-build publication platform (5 chunk sizes), metrics collector (`host.memory.available`).
- Kept `freemem()` only inside the sampling reader itself (fallback for unknown platforms / the last resort of the helper).
- Tests: walk-farm `🍎️available-memory` rewritten against the shared reader (fixture sizes 0 vs 8); host-capacity `🔋️available` gained the helper test and a live oracle comparing the reader to an independent parse of the live `vm_stat` (0.6x..1.5x). The existing fixture (`🔋️available/🔣️.json`: vm_stat + /proc/meminfo texts to bytes, independent Python parser) is the shared language-agnostic fixture; Rust reads the kernel through mach FFI, not text, so it has no text-fixture twin.

## Measured (this host, now)
| | before (`freemem()`) | after |
|---|---|---|
| memory read | 2711 MB (254 MB when GW measured) | 15354 MB |
| walk-farm size (10 cpus) | 3 (0 at 254 MB) | 8 |
| owner pool size (800 MB child) | 0 | 9 |
| test-file need `cargo-orchestration-headroom` (5632 MB) | unmet | met |
| test-file need `real-graph-headroom` (10240 MB) | unmet | met |

## Verified-by
- bun test: host-capacity `🔋️available` 19 pass; walk-farm `🍎️available-memory` 2 pass; metrics collector + broken tests 66 pass; sealed verdict 4 pass / 1 fail (`a group under assembly leases...` hangs identically with the old line restored: pre-existing); owner-pool `🎛️one-budget` 10 pass alone. Owner-pool tests run per file: 25 of 26 files pass; `🗃️shared-closures` fails 2 on a mojibake path `storage/📁️directory/ð¦ï¸.ts` (ENOENT in source-admission, unrelated to memory). Run as one bun process they show 28 cross-file failures (shared process state).
- test-file tests: 15 pass / 1 fail (`running-budget` needs `SEMIO_TEST_ARTIFACT_DIR`, env), remote `local-slot` vs `fleet-saturated` (offload reason, not memory).
- `bun build --no-bundle` parses every edited file.

## Not done
- Rust text fixture twin (none needed). Promotion carries TS: GW5/GW5b/FM measurement of live farm size after promotion still pending.

## Follow-up (coordinator): three root causes

1. `🗃️shared-closures` ENOENT on `storage/📁️directory/ð¦ï¸.ts` (found by tracing `concurrentEditV1` from the authorizer closure walk): **Bun's `Transpiler.scan` / `scanImports` return every non-ASCII import specifier as its UTF-8 bytes read as Latin-1** (`"../🟦️.ts"` arrives as `"../ð\u009f\u009f¦ï¸\u008f.ts"`, `"./é.ts"` as `"./Ã©.ts"`; Bun 1.3.14). Every import with an emoji/accent in the taxonomy named a file that does not exist. Fixed at the source in the runtime adapter `🔨️modules/⚙️runtime/🍞️bun/🧩️tooling/🟦️.ts` (`transpiler()` now repairs `scan().imports` and `scanImports()`; `unmangledSpecifierV1` probes the engine once with a non-ASCII specifier and decodes back only when the engine mangles, strict UTF-8, a path that is no valid UTF-8 stays; an engine that answers correctly is untouched). All 20+ callers of `TranspilerV1` benefit. Test `🔨️modules/⚙️runtime/🧪️tests/🔬️specifier-bytes/🟦️.ts` (8 pass): ASCII, accented NFC, NFD (`e`+U+0301 stays decomposed), emoji + U+FE0F, CJK, dynamic import, require; oracle = an independent regex over the same source. `shared-closures` now 2 pass.
2. Sealed verdict lease test hang: not memory. The fixture label `H` is a candidate whose self-check command hangs on purpose; the test promoted it with the default policy, so the hang was cut only after `check.commandMilliseconds` (60 s) stretched by host load (load 40 on 10 cores: 187 s, canary 375 s), while its sibling in `🗂️store` uses a 700 ms budget. Fixed in `🏛️sealed/🧪️tests/🧾️verdict/🟦️.ts`: the `H` promotion uses `{commandMilliseconds:700,ceilingMilliseconds:8000}`, the test gets a 120 s timeout. 5 pass (was 4 pass / 1 fail by timeout).
3. Owner-pool suite 28 failures in one process: every one was `ENOENT mkdtemp .../st501/.../tmp/...`. Cause: `os.tmpdir()` pointed at the test sandbox of the in-process birth, but the sandbox was disposed by an `afterAll` registered by the *first file that imported the module* (`createTestSandboxV1` `atTestEnd`), and the birth receiver itself closed (admission closed, environment restored) in the module-level `afterAll` of that first file, while later files still ran in the same bun process. Fix: (a) `🧪️testing/📥️invocation/🟦️.ts`: the receiver is closed by the *last* end-of-file hook: a `holds` counter, one hold for the first importer and one for every file that declares its birth (identical declarations hold too); (b) `🪪️native-birth/🟦️.ts`: the birth's sandbox is created with `disposeAtTestEnd:false` because the birth releases it when the receiver closes (`prepared.release()`), the process-exit hook remains the backstop. Result: all 26 owner-pool files in one process: 150 pass / 1 fail (was 137 / 14, before fix 1 it was 124 / 28).
   - The one remaining failure is not shared state: `🌊️early-wave` "optional HEAD does not block an accepted manifest..." fails alone too (`required-blob-times-out`: expected `client.usable()===false` after a required blob PUT timeout, the fleet client stays usable). Pre-existing product-vs-test disagreement in the graph fleet client breaker, not touched.

Verified: `bun test` of the runtime specifier test, sealed verdict, owner-pool per file and in one process, walk-farm available-memory, host-capacity available, invocation law test (16 pass, its failing lines are the intentional failing child fixtures). Rust: no change.
