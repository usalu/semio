# Measured development feedback sample

Read-only inspection of ten named local run records and bounded selected log lines. Durations are wall-clock record values; Cargo profile time is its own reported interval. Compiler lines and unit-cache miss messages are textual event counts, not unique units or proof that all were compiled locally.

| Run prefix | Result / wall | Observed phase evidence |
| --- | --- | --- |
| 133438189Z-4985 | Passed, 638.1 s | Capacity wait explicitly reported through 301 s; Cargo test profile 4m48s; 102 `Compiling` lines, 82 unit misses; four tests finished within 0.02 s. |
| 135015270Z-29253 | Passed, 335.1 s | Cargo test profile 5m23s, 79 compiling lines; five tests effectively instantaneous. |
| 140517839Z-53742 | Passed, 35.0 s | Cargo profile 31.69 s; one compiling line, 112 unit-miss messages; six tests 0.03 s total. |
| 141155740Z-66786 | Passed, 231.2 s | Cargo profile 1m41s, six tests 3.07 s; the difference is not proven wholly admission. |
| 141629288Z-75923 | Failed, 661.1 s | 44 compiling lines and E0599 missing `parent_booking_observer`; no successful test. |
| 142948221Z-795 | Failed, 65.2 s | E0428 duplicate `shared_typed_root_projection`. |
| 143404830Z-5525 | Running at read | No terminal duration or forecast. |
| 132624784Z-91817 | Failed, 77.4 s | Capacity wait reported initially; E0609 stale receipt test field. |
| 132758374Z-94360 | Failed, 6.0 s | Concurrent workspace manifest had missing inherited `libc`; no Cargo test selection. |
| 132924565Z-96818 | Passed, 185.7 s | Cargo test profile 2m24s; one physical test completed in 0.00 s. |

The strongest measured improvement opportunities are early, same-held-cut manifest/type checks before expensive release codegen; matching-key artifact reuse with verified compiler, source and configuration custody; and trustworthy phase timestamps distinguishing waiting, preparation, compile, link and test. The 661-second type failure makes early checking valuable, while the 301-second observed wait demonstrates that cache work alone cannot remove host admission delay. Unit-miss lines do not count recompiles; record real spawned/compiled/restored units and reason categories rather than extrapolate from them. These are candidates, not measured speedup claims. Maintain current pressure floor and fail closed on uncertain source, partial generated inputs or stale worker proof. No workload, promotion or remote action was started.
