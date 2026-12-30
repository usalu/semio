# Test split runner: built and proven, no gain for the EN 1996 editor binary

## Finding
Recommendation: do not switch it on for the norm editors. The critical path is one test, not many tests queued behind a per-process set-up.

| Run (copy of integration-161cb9a8b35c016b, p871e8, 2026-12-23) | Wall | CPU (user) |
|---|---|---|
| cargo run 043858301Z, one process, 8 threads | 450.95 s | not recorded |
| runner, 4 processes | 476.75 s | 446 s |
| `unit_tests::quick::history_edits_end_to_end` alone | 631.20 s (machine busier) | 448 s |
| `unit_tests::every_declared_body_key_renders` alone | 10.45 s | 6.2 s |
| `…the_elevation_window_renders_in_english_and_german` alone | 4.62 s | 1.8 s |
| `tests_9::renders_a_single_check` alone | 3.08 s | 1.0 s |
| `tests_8::renders_this_standards_catalogue_headline` alone | 3.22 s | 1.1 s |

The other tests that report "running for over 60 seconds" in the full run are fast alone: they wait, inside the same process, behind `history_edits_end_to_end`. Splitting cannot go below that single test. The lever is that test itself (one core, about 450 CPU seconds in the prototype profile); it was not profiled beyond a short sample.

The runner result equals the cargo run: 60 passed, 0 failed, 0 ignored. Peak memory of the four processes: 579 MB together, 173 MB the largest.

## Runner
`test-split-runner.py`, self test `test-split-runner-selftest.py` (pass, fail, ignored, should panic, abort, filters, --nocapture, SIGTERM): all checks passed.

One line for `norm-frozen-build.sh`, before `exec` (only if wanted):

    export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="python3 -I $here/test-split-runner.py"

Not verified: that `repo capacity run` / `repo cargo` hand the variable to cargo. It is in no unit-key environment list.

## Release job graph model: "font-assets cache; font-assets outputs"
Cause: commit d9a463a0f42c (780) made `semio-framework-canvas-font-assets:build` uncached with no outputs; the model's table still says cached with a store receipt.
Patch `release-job-graph-font-assets.patch` (not applied; `git apply --check` passes): table row follows the target, both checkers require outputs only for cached jobs.
Python model: disagrees before, agrees after. Bun test: 3 pass 6 fail before, 4 pass 5 fail after; the 5 remaining fail live with `Unknown runtime component cad` (stale descriptors, already listed as open).

## Passing the runner through
`repo capacity run` passes `CARGO_TARGET_<host>_RUNNER` to its child, `repo cargo` removes it (deny list in `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json`). `--config target.<host>.runner=[…]` after the subcommand reaches cargo. Proven on a probe crate: without it the variable set by the caller never arrived; with it the runner ran (`[test-split] 4 tests in 2 processes`), and no unit was rebuilt. `norm-frozen-build.sh` adds it for test runs when `NORM_SPLIT=on`.
