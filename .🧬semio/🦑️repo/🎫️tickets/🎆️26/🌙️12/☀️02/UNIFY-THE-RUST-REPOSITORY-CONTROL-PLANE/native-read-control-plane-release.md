# Native Read and Release Verification Cut

This release combines the authenticated resident task-inputs read, source-bound release verification with two bounded Rust observation batches, native store-read probe coalescing, stricter prerequisite cancellation, bilingual operation help corrections, and the admitted Bazel source-boundary repairs. It also updates installer types and canonical validator imports in the release publisher and installer.

## Exact source

The ordinary `repo run repo-mcp:build:release` command sealed source `79c56013baa1336361f26d0eb1ccd50e53d7a79a6a72ba962eb7fa3feb58a028` with 173,136 files and 1,704 MiB after 70 seconds. The first observation detected a concurrent edit in the Bazel producer test; the retry observed its settled fixture. All 57 selected physical authored files matched their intended SHA-256 and exact frozen rows. The complete rows also matched the sealed receipt digest.

Fresh locked unit graphs and physical source audits passed all 358 first-party units on Linux ARM64 musl and Windows x64 MSVC. The authored CLI build script was recompiled with the pinned compiler and regenerated all 13 inputs. The revised operation catalogue changed `build-help-index.json`, `build-help.rs`, and `build-routes.json`.

The exact sealed Rust task model passed all 10 maintained tests. The exact sealed store probe passed all three maintained tests, including no physical read after pre-cancellation and a shared in-flight observation when a device is blocked. The separate platform probe also exercised the physical Linux directory path. The earlier admitted Bazel fixture used the installed native frontend, ran four cases and 28 assertions, and successfully executed the actual scoped Bazel action using a 512-file captured implementation with a persistent action worker.

The [release-source throughput report](release-source-verification-throughput.md) records the pause-safe observer change and the retained release benchmark.

## Qualified native installation

The registered production build returned successfully in 602.110 seconds. Cargo timings reported 455.820 seconds for 397 units and 137.680 seconds for the final executable. Both prepublication checks successfully used the prior verified Rust worker for 173,017 independently observed file digests. The measured publication workspace body spent 29.828 seconds in its own work compared with 40.661 on the preceding cut, a 26.6% decrease. The controlled alternate benchmark separately held the exact file set and worker constant.

The compiler broker restored 348 outputs in the new lane, all with exact keys from the preceding production lane, and compiled 35 backend units. In the previous lane it restored 338 outputs and compiled 45. The final executable's compiler observation rose from 77.500 to 136.359 seconds. Unsuccessful optional fleet lookups and claims summed 30.807 seconds in the new lane and 1.414 seconds in the previous one. These per-event sums can overlap. Both lanes had zero remote restores.

The immutable qualified executable is `13b9e2b2598b0feabd5e81a2f332a8136214163faaf0e6370a64869cece8da1e`. Its matching source-bound receipt digest is `a60285315b6718f5c86cb17bc9f826c09ee0ac0c95cb6013c0b93f611684ee5e`. Both acceptance reports independently retained those exact binary, receipt and source identities through all 11 planner and 13 public interface suites. The exhaustive help comparison passed 412 bilingual invocations with 54 documented output changes and zero unexpected differences.

The supplemental public gates exercised both languages after a checkout edited its execution requirements. Empty affected test sets stayed on the native route and a directory that selected a test reached the execution owner. The claims gate compared native and Bun journal bytes under four simultaneous native writers, with exactly one winner. The real authenticated task-inputs fixture passed all 132 assertions for the immutable candidate and repeated all 132 through the independently installed public dispatcher.

The managed installer first activated and repeated the same private native-only generation, preserving its dispatcher and profile identities and executing guarded Bun. It then activated `82244f78a2d869d58631894a592332b85289b5e6ac7829ec18fc14d6eb34e406` at `/Users/ueli/.local/bin/repo` with the same executable and receipt. Independent reads verified that the generation contains only its executable, pair and release receipt. Installed CLI, localized dispatch, Ajv and official MCP agreed on all 33 build routes. The installed claim test repeated the private multiwriter proof. The measured startup medians were 8.5 ms for help and 8.5 ms for version against a 25 ms limit for each. [Installed build route ownership](native-read-control-plane-route-ownership.md)

The exact optimized binary and installer ran on macOS ARM64. The Linux and Windows reports above verify their physical source envelopes. The current seven-class Bazel matrix and subsequent task-planner work landed after this source seal.
