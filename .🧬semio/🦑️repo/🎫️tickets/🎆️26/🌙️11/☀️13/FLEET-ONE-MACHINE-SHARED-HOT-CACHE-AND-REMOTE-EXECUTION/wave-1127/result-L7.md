# L7 (1201): suite-law and typecheck reds

Stage: /Users/ueli/semio-wave-sp/1201/L7/stage (on live, independent of H413d: no shared suites file).

Reproduced on live (caching + process suite-law test files) three reds, all fixed in the stage:
- caching unrouted: `🩹️patches/🧪️tests/💽️namespace/🟦️.ts` -> routed into suite `nx-output-observation` (next to the other patches test).
- caching budget: `🦀️cargo/📦️units/🚪️launch/🧪️tests/🟦️.ts` spawns a process but sat in the 15 s `cargo-units` tree -> routed into `cargo-units-processes`.
- process: suite `cargo-assertion-custody` had no project target -> added `test-cargo-assertion-custody` (copy of `test-cargo-driver`).
- typecheck: root `🧪️tests/🦀️rust-warnings/🟦️.ts` exists on live but is outside the module and absent from check copies (TS2307 in the stage check). `rustWarningScopeChecks(root)` moved into the verify module `🦀️rust-warnings/🟦️.ts`, taxonomy-lanes imports it statically, root file deleted, direct-tool-spawn ledger path updated.

Status: verification below.
Status: READY. Caching suites 4/5 pass in a partial overlay (fifth lacks the excluded ✏️s tree only), process suites 8/8, tsc 0 diagnostics.
