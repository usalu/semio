# Unit test fixes 2026-12-09

## Result
Both tests pass on the current tree without any edit from this task. No file was changed except this report.

## Findings
- Test 1 `quoted_original_close_denies_zero_fuel_and_preserves_partial_owner` is compiled into the cargo test target `original-return-and-retirement-contracts` of crate `semio-framework-job-context` (`job/⏱️context/🧪️contracts/owning.rs` includes `♻️retirement/🎟️context/🧪️tests/🎟️work/🦀️.rs`), not into `semio-framework-job`.
- Test 2 is a lib unit test of `semio-framework-action-bus`.
- `job/⏱️context/🛬️owned/🦀️.rs` was rewritten by a peer at 14:15 on 12-09 (adds `ReceivingExit` tracing, `original_receiving_step_items`, `refuse_impossible_receiving_need`); `adopt_original_credit` still ends with `owner.scope.take();credited.narrow_credit(budget)?`. The tests were green against that state, so the earlier failures were cured by peer work in this file; I could not reproduce them and attribute no further root cause.
- Test and fixture files were last modified 12-08 15:08-15:11 and were not touched.

## Commands (native, `-j 4`, lane `C:\t\ut`)
Windows needs `--config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false'`, `CARGO_BUILD_BUILD_DIR` equal to the target dir, `RUST_MIN_STACK=134217728`.
- `cargo test -p semio-framework-job-context --features testkit --test original-return-and-retirement-contracts` : 25 passed, 0 failed (incl. test 1).
- `cargo test -p semio-framework-action-bus --lib settled_construction_admits_exactly` : 1 passed.
