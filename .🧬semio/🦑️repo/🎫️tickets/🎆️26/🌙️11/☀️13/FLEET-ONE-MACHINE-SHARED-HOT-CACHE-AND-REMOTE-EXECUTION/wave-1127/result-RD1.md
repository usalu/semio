ready to land: /Users/ueli/semio-wave-sp/1206/RD1/a (gate check pending (train); queued RD1a at the head of H403/queue.txt)

# RD1: why the fleet cache refuses cargo units (3020 divergences) and the structural fix

Status: RD1a staged at `/Users/ueli/semio-wave-sp/1206/RD1/a` (proof and queue state at the end of this file).

## Where divergences are recorded
- Server directory (on this host): `.cache/b/p/m/fleet/cache-server/fleet/`
  - `divergences.json` (newest 1000 rows, lifetime total 3021, per class: unit 2908, owner-pool 82, project-inference 16, closure 12, other 3)
  - `evidence/<ms>-<class>-<key12>-<origin>/` (`meta.json`, `kept.ac`, `refused.ac`, `kept.N`, `refused.N`: both blobs of every differing output, kept for 194 pairs, 80 of them units)
  - `provenance.jsonl`, `consumption.json`; counters in `../v1/counters.json` (ac conflicts 3130, hits 9 902 989, misses 11 979 456, puts 3 183 673).
- Code: `🏗️build/🌐️remote-cache/🧾️provenance/🟦️.ts` (`diverged`, `provenanceStreamIdentityV1`), `🗂️evidence/🟦️.ts`, `🧾️diff/🟦️.ts`.

## What differs (80 unit pairs fetched and classified; analysis scripts in the scratchpad)
Classification of the 80 kept unit pairs by byte/strings diff (script `classify.py`):
| class | pairs | what differs |
|---|---|---|
| crate metadata | 16 | the crate's own StableCrateId: `-C metadata` and `-C extra-filename` suffix (rmeta holds `-897c1baef543ac8a` vs `-9fd8e05e0073dfee`), every v0 symbol hash (`Csjim3Ncu1lDT_` vs `CscQgWG6QYKQS_`), the SVH in `.rmeta.semio-deps`. Same rustc (`1.99.0-nightly 9f36de775`), same dependency ids, no path anywhere. This is ALL recent rlib/rmeta divergence (every unit pair since 17:54 today: value_sort, pack_json_float, schema_registry, schema_composition, async_timer, io_base64, native_dynamic_clone) |
| stream noise | 14+ | stderr only: macOS sandbox diagnostics (`output of xcrun while finding MacOSX.sdk`, `linker stderr: couldn't create cache file ... xcrun_db`, "3 warnings emitted" vs "1 warning emitted") |
| dep-info/source spelling | 14 | `.d` and rmeta name the crate root as `.../📦️packages/🦀️rust/../../🦀️.rs` on one machine and `.../🦀️.rs` on the other (older, canonicalSourceArgumentsV1 already fixes it, last seen 11/xx) |
| OUT_DIR path in rmeta | 2 | `include!(concat!(env!("OUT_DIR"),..))`: `.cache/b/r/m/u/l/p30daf7/.../out/private.rs` vs `.../pb1bdaa/...` (serde_core; canonicalOutDirectoryArgumentsV1 already fixes it, last seen 18:16) |
| linked binaries/dylibs | 9 | install-name/debug-map paths, build_script_build, proc-macro dylibs (older) |
| rmeta table order | 6 | same size, 14 to 361 differing bytes, no strings: parallel front-end definition order (`-Z threads=0`, handled by deterministicFrontEndArgumentsV1 for shared units) |

The crate-metadata class is two-valued: for key fe109020802b (value_sort) every writer produced one of exactly two blobs, df9dc8ed or fe209437, and the SAME machine produced both at different times (g1-m01 kept df9dc8 at 15:18 and fe2094 at 19:50; g1-m08 likewise). So it is not a property of a machine but of the build context.

## Cause
`unitKeyV1` leaves `-C incremental` out of the key on purpose (normalizeRustcArgumentsV1 drops it; a shared build strips it before rustc runs: `withoutIncrementalV1`). But the canonical metadata (`slotMetadataV1`, `🛰️fleet/🪪️identity/🟦️.ts`) is a hash of the slot parts, and the slot parts contain the profile string `...;inc=1|0` computed from `unit.incremental` of the command line Cargo gave. Cargo gives workspace members (every `semio_framework_*` crate) `-C incremental=...` in the dev profile and none under `CARGO_INCREMENTAL=0` (workers, MCP staging, jobctx, document checks, tests). So one key was compiled non-incrementally by everybody but under `-C metadata=H(...inc=1)` by an incremental Cargo and under `H(...inc=0)` by a non-incremental one: two StableCrateIds, two bytes, first writer wins, the other is refused as a divergence; and every dependent of such a crate inherits the other id and diverges again. Registry crates are never incremental, which is why only workspace members show this class.
This is also why cross-machine hits never materialised for these units: the key matches, the entry is served only to the group that happens to have the kept writer's flag; all other machines keep rebuilding and having their put refused.

## Fix (RD1a)
`slotMetadataV1` derives the metadata from the slot parts with the incremental flag of the profile part fixed to the non-incremental value (`;inc=0`), i.e. exactly what every non-incremental build produced before: existing cache entries of CARGO_INCREMENTAL=0 builders stay valid and unchanged, only the incremental variant is retired. The slot (and its manifest) still separates incremental from non-incremental. Rule: whatever is not in the key must not be in the metadata.
Files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🪪️identity/🟦️.ts` (+ new test `🧪️tests/🆔️metadata/🟦️.ts`, fixture `🧪️tests/🧫️fixtures/🆔️metadata.json`, independent Python oracle `🧪️tests/🐍️oracle/🆔️metadata.py`). No Rust twin exists (`slotMetadataV1` is TS only).

## Proof
- Failing-first: stage `/Users/ueli/semio-wave-sp/1206/RD1/a0` (tests only, live code) via `repo capacity run --memory=2048 --lang=en -- repo stage test`: 0 pass / 3 fail. The four builds of one unit (two roots, two homes, with and without Cargo's incremental flag) give `ebe84589fe69d6b7` when incremental and `e3db5cebffedc994` otherwise; the independent Python oracle (`🆔️metadata.py`, reuses the slot oracle, treats `-C incremental` as absent) returns `e3db5cebffedc994` for all four.
- With the fix: stage `/Users/ueli/semio-wave-sp/1206/RD1/a` same command: 3 pass / 0 fail (18 expects), "stage test passed in 641.6 s". Logs deleted with the ticket generated folder; run dirs under `.cache/f/runs/`.
- Side check in my scratch overlay (not the gate): identity tests (`🪪️identity/🧪️tests` three files) 16 pass; the existing real-cargo test `🧪️tests/🆔️metadata/🟦️.ts` ("a body edit keeps its metadata, dependant stays a hit") fails identically WITH AND WITHOUT my change (b: miss instead of local-hit), so it is not caused by RD1a; it is a pre-existing red (interface cutoff) that someone should look at.
- Precheck (`conflicts.py` on a copy of the queue with RD1a at the head): `RD1a OK`. Queued at the head of `T/🧰️scripts/H403/queue.txt` as `RD1a /Users/ueli/semio-wave-sp/1206/RD1/a`. Bases (live identity file) unchanged at queue time.

## Divergence-rate expectation and how to verify
- Last 24 h: 244 unit divergences, 207 of them rlib/rmeta-bearing (the metadata class; 163 distinct keys). After the fix and after each machine runs the new wrapper (sealed snapshot promotes at most 24 h after landing; workers that never adopt keep writing the old variant): expect those 85 % to go to about 0, leaving about 15 % (about 35/day) of stream noise (macOS sandbox xcrun/linker diagnostics, `provenanceStreamIdentityV1` does not normalise them), the occasional linked binary/dylib and parallel-front-end rmeta order. Units whose first writer already is a non-incremental (`inc=0`) build keep their entry, because the new metadata equals the old non-incremental one; only the incremental variant is retired, so no cold start of the cache.
- Verify (server host, no token needed): `.cache/b/p/m/fleet/cache-server/v1/counters.json` groups.ac `conflicts` (3132 at 22:20 12/06, rate before about 10/h) must stop growing by the metadata class; `fleet/divergences.json` `rows` with `differing` rlib/rmeta after the landing plus 24 h must be near 0 and `lifetime total` (3021) should grow by < 40/day; pairs of evidence in `fleet/evidence/*-unit-*` must show no `-<16hex>` change in the rmeta strings (`classify.py` in the scratchpad lists the class per pair). The ac hit ratio (`hits/(hits+misses)`, 0.453 now) should rise for the cargo units because puts of these units are accepted from every machine.
- Open, not fixed here: stream-only divergences (about 15 %, a server-side normalisation of the macOS xcrun/linker diagnostics and `N warnings emitted` count in `provenanceStreamIdentityV1`); the pre-existing red `🆔️metadata` real-cargo test; worker adoption of new code (see RX4: workers run up to 24 h old sealed snapshots).
