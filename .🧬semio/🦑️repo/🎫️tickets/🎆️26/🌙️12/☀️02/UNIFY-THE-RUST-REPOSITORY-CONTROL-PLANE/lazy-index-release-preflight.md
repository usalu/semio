# Lazy JSON Index Release Preflight

The currently installed optimized release remains `6009de912e97` with receipt `d4933ec57e29`. It returned the formerly timing-out 4,096-edge numeric request in 72.99 ms median through the stable dispatcher. The lazy index is available as the separately built debug candidate `567e934a9ce5` and requires a new qualified release before asserting optimized latency. [Installed release](controlled-decoder-release.md)

## Exact tracked scope and source bounds

The lazy change touches the member-index leaf, the cursor’s focused member test, and the neutral JSON fixture. Its owner reported 11 focused tests, 71 related laws and 126 actual private public inputs checks. It does not change manifests or locks. The read-only live preflight pinned hashes of those three files and the root and framework workspace manifests and locks, Cargo configuration and toolchain. Other owners may still change the shared registry. The purpose of this witness is to detect drift before a later source capture.

Fresh pinned `--locked --release --unit-graph` runs produced 400 MSVC x64 and 403 Linux ARM64 musl units, including registry dependencies. Both strict physical source audits accepted all 364 first-party units. The JSON parser library used 259,043 bytes in 17 files and 3,274 active lines. The member index was 15,678 bytes in one file and 315 active lines. The MSVC CLI library used 3,140,148 of its 3,145,728 bytes and 190 of its 192 files. Its next source registration needs a fresh check. [Existing pointer, duplicate and cancellation laws](native-json-member-index.md)

## Compile-free paired measurement

The two measured executables were the immutable eager debug `191dd29d39e4` and lazy debug `567e934a9ce5`. Seven interleaved pairs followed one warmup, with identical request bytes for each pair and identical raw responses for every case. The late-disorder case swaps the final two lexicographically ordered keys, giving the lazy index a nearly complete ordered prefix before activation. Child CPU is observed user plus system time. Wall measurements include host scheduling.

| Request | Median child CPU, eager → lazy | Median wall, eager → lazy |
| --- | ---: | ---: |
| Ordered, 32 edges | 55.44 → 53.63 ms | 71.53 → 63.82 ms |
| Ordered, 4,096 edges | 919.14 → 907.79 ms | 1,073.27 → 1,207.20 ms |
| Numeric, 4,096 edges | 1,004.25 → 769.48 ms | 1,304.00 → 866.01 ms |
| Late disorder, 4,096 edges | 917.52 → 845.49 ms | 1,122.99 → 896.82 ms |

The ordered long request used slightly less child CPU and took longer in this sample. Its owner’s independent seven-pair measurement recorded lower CPU and wall time on that shape. Both measurements preserve the same output. [Compile-free verifier](measure-lazy-index-release.py) · [Independent owner measurement](native-json-member-index.md)

## Observed compiler cache reuse

The joined broker evidence uses complete `(crate, unit key)` values across finished managed lanes. From the `679b007c` lane into `3c2764e7`, 16 previously observed keys restored locally, one restored from fleet, and 38 were compiled again under the same key. From `3c2764e7` to `6009de91`, 30 restored locally, two from fleet, and 27 exact known keys were compiled again. This establishes reuse and lost reuse independently of Cargo’s broader `fresh` flag. It identifies neither the exact retirement action for those misses nor what a future build will find in the cache. [Managed experiment and measured concurrency](controlled-decoder-release.md)

## Sealed release

The refreshed checkpoint passed 364 first-party source envelopes on each target. The verification covered 46 exact paths across the workspace, lazy parser, canonical queue schema and ordering, native transaction registration and fairness, and Graph Store owners. Pinned platform plans built directly from the sealed manifest matched the live checkpoint plan after rebasing physical source paths. The sealed strict audits also passed 364/364 on both targets.

The sole registered release requested 3,587 MiB through standard capacity admission. It waited 44.208 seconds alongside another admitted operation, then held the full reservation and inherited it through physical capture. The first observation sealed 173,226 files and 1,705 MiB in 86 seconds. The source digest is `a2d286d6b79626972f6792d93382e9d0510b196e24c22847817c9d2afbef9073`. Every requested witness matched the physical seal and its addressed rows.

The compiler planned and acquired two local slots immediately. A physical process sample saw simultaneous native Rust compilers for pack JSON and diagnostics at 97.2% and 38.5% CPU. A separate exact-seal Bun exercise passed both queue-order and schema checks with 11 assertions. It imported the sealed tests from an isolated runner, checking independent byte ordering and the real queue directory. Native transaction and Graph Store owners remain independently verified source prerequisites. The current optimized CLI's Cargo plan does not select the new native transaction crate. [Queue order](queue-ticket-order.md) · [Native transaction](native-lease-queue-fairness.md) · [Graph Store owners](native-graph-store-opening.md)
## Optimized qualification

Cargo completed in 388.239 seconds. The managed producer took 648.861 seconds through normal disk-watermark maintenance, and the enclosing capacity command exited 0 after 697.353 seconds. The prior 3,587 MiB run took 593.226 seconds in Cargo and 826.510 seconds end to end. Both used two slots. This run compiled 180 units and restored 207 fleet and two local results. All 209 restored keys match full crate and unit keys observed in its predecessor, and 32 matching keys still recompiled. The final executable used 1,077.3 MiB peak and 91.820 seconds. Cache mix and host load also changed across the two runs.

Binary `cad593512c58dc031ea237f915542f928f197477fdf69a9dd6e7e75b8373be96` was frozen with release receipt `ea6b75c4c695782d2b71246883fb1027a17172f825ebcbe7fc1f09e6dfac8603`. Its 11 planner and 13 public interface checks passed, as did 412 bilingual help comparisons with byte-identical output, the authenticated retained and resident task-input exercise with 132 assertions, and two consecutive normal native installations in a private home.

Seven interleaved pairs against the exact predecessor `6009de912e976c0933cd3a76bc3afe1c90b45f4bb965af845cd99ba2dcace60a` yielded identical raw output on all four graph shapes.

| Request | Median child CPU, eager → lazy | Median wall, eager → lazy |
| --- | ---: | ---: |
| Ordered, 32 edges | 6.92 → 6.10 ms | 8.01 → 7.83 ms |
| Ordered, 4,096 edges | 63.93 → 53.55 ms | 67.08 → 58.27 ms |
| Numeric, 4,096 edges | 57.99 → 53.10 ms | 63.09 → 57.26 ms |
| Late disorder, 4,096 edges | 62.78 → 65.19 ms | 67.57 → 69.04 ms |

Windows MSVC x64 and Linux ARM64 musl passed pinned physical source preflight. The enrolled Windows worker was visible via a signed readiness query, but authoritative ready-state and replica reads require host consent for the shared network volume. This cut has no real Windows runtime evidence. [Paired measurement](measure-lazy-index-release.py)

## Installed generation

The final strict source verification accepted the original seal with zero changed and zero extra entries. Normal release activation selected generation `807fe5bde99255f64cb967035cc9305d6e06b7276256ff513b530d68eca3d085`. Its directory contains the Rust executable, pair manifest and release source receipt. Independently hashing both the installed executable and the receipt reproduced the frozen digests.

The stable PATH command passed the seven-run strict startup budget with medians of 8.3 ms for help and 8.4 ms for version against a 25 ms limit. The installed public CLI, localized route, Ajv schema and official MCP agreed on all 33 build operations. The 70 launch observations retain nine operations without a registered Rust handler. [Installed route ownership](🗑️generated/lazy-index-preflight/build-route-measurements-installed.md)
