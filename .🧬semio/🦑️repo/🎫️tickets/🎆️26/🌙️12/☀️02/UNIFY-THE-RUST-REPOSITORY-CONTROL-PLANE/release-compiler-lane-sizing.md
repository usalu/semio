# Compiler Lane Sizing in the Managed Release

The provisional source cut `ec245d93531f` runs in compiler lane `qa97475`. The top-level run's public capacity observation recorded eight jobs, eight CPU units and a 3,587 MiB live reservation. The compiler plan then selected and immediately leased one of ten platform cores. The measured availability sample around planning was 7,017 MiB, with a 2,048 MiB machine floor. The compiler reported the reservation-class limit.

The observed one-job curve was 717 MiB. Together with the 3,587 MiB reservation for eight jobs and the authored 20% class scaling, this gives 307 MiB of fixed overhead and 410 MiB per job. The compiler admission therefore receives 3,280 MiB of job memory. Its global worst-case pair is 2,150 + 1,450 MiB, so the pair exceeds even the whole 3,587 MiB reservation. The current planning scope is a 399-unit release build. Neither globally largest class appears in the exact Windows x64 or Linux ARM64 locked Repo binary plan.

The planner reads the live grant through framework process host capacity's `readLiveHostCapacityJobMegabytesV1`, subtracting the carried fixed overhead from the same ledger row. Its `planCompileUnitsV1` uses that job budget with `cargoUnitsFittingV1` before the counted compiler lease and the Cargo jobserver are created. The Cargo launcher has already admitted the actual selected compilation graph when it calls `compileUnitsForHostV1`. Its per-unit broker then independently guards the admitted compiler processes.

The pre-lane history had 1,809 observed unit identities. The planner's authored nearest-rank 75th percentile was 230 MiB and the configured minimum made the inferred typical unit 256 MiB. That quantity controls the normal memory limit; the separate largest-class calculation was the bottleneck in this run.

| Current local unit RSS through the 314-sample reading | MiB |
| --- | ---: |
| Median | 167.5 |
| P90 | 291.1 |
| P95 | 364.0 |
| P99 | 479.8 |
| Largest so far | 797.6 |

These observations precede compilation of the final CLI units. The previous release measured 1,187.6 and 977.7 MiB for its CLI library and final executable. Values from different cuts should be used with their own exact scope and operating conditions.

The current lane also recompiled 26 exact keys that were actual local hits in its preceding release, including proc-macro2 and syn. Their compiler durations summed to about 16 seconds at that sample. Most misses instead corresponded to different keys, including 130 Value-family units whose compilation totaled about 59 seconds at that sample. The cache and parallelism findings are independent. The managed run and its admission were left in place.


## Graph-aware admission

The launcher now passes Cargo's captured and source-admitted unit graph to the memory planner. Each occurrence of a measured package, target and target kind consumes its own peak class, including distinct host and target variants. Unknown targets use the standard unit allowance. An unavailable graph uses every authored peak before adding typical units. Host pressure, CPU limits, the per-unit broker and the warden continue to apply.

The finished macOS compile measured the CLI library at 1429.3 MiB and the executable at 1355.7 MiB. Their authored classes are now 1536 and 1450 MiB. The framework test and kernel library retain their measured classes. At the observed 3280 MiB job reservation, the two CLI classes fit together, while a third typical compiler does not.

A replay against 385 macOS artifact frames and locked 396-unit Windows and 399-unit Linux Cargo graphs admitted two compiler jobs under the observed grant. The previous planner admitted one. This is a scheduling result. Elapsed build improvement requires a comparable release with the updated scheduler. Two maintained suites passed 33 tests and 54,520 assertions with one native Windows script test skipped on macOS. Their language-neutral vectors and independent Python model cover target identity, duplicate targets, unknown graphs, threshold equality and the conservative unscoped calculation. The affected TypeScript source and test dependency closure passed type checking.

All 399 units of the prior macOS compilation finished, but the release publisher rejected the source seal. Test scratch directories had been created inside the sealed source during qualification. The release owner is preparing a fresh source and moving test working directories outside the seal.


## Production artifact producer

The first graph-aware cut, 3e9f84c39c7c, still granted one job during actual release compilation. The repository Cargo command passed its graph, but release publication calls a distinct framework artifact producer. That producer already held the complete admitted Cargo graph and omitted it when asking for compiler capacity. Both production paths now supply the same exact graph to the same planner. The production artifact capture test failed with an absent graph before the correction and passed 202 assertions, including a job-count comparison with an independent SQLite window sum, across 15 recipe, capacity, jobserver, cancellation and source-change cases afterwards. The correction landed after this source cut. A production run including it must establish actual concurrency and elapsed time.
