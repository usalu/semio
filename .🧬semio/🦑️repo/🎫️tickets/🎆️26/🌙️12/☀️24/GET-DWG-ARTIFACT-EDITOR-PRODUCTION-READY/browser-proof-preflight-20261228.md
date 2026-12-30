# Packed DWG browser proof preflight

Read-only source review; no build or Chromium run was started.

## Proof announcement precedes independent verification

`verify-dwg-fixtures.mjs` invokes `proof()` immediately after the first Chromium fixture has produced AC1024-prefixed seed/edited bytes and a non-empty PNG. This logs “DWG browser proof passed” in `verify-dwg-origin.mjs` before the architectural case, unsupported-graphics case, keyboard case, cancellation case and, critically, the independent `acadrust` semantic round-trip oracle. The Chromium test compares screenshots and changed byte arrays, not line entities or their coordinates. Therefore this early line can appear even when later checks fail or when changed pixels are not evidence of a retained authored line. Staging itself correctly waits for the entire child process to exit successfully before publishing, so this is a misleading progress claim, not a bypass of that gate. Move the pass announcement after the receipt assertion, or label it explicitly as the initial visual round trip.

## Concurrent Rust test handoff requires isolation

The fixture maker and final oracle are invoked as `repo test-rust` without `--no-merge`, while their input and output locations depend on per-invocation environment variables `SEMIO_DWG_UNSUPPORTED_INPUT`, `SEMIO_DWG_ROUND_TRIP_DIR`, and `SEMIO_DWG_ROUND_TRIP_RECEIPT`. The repo test-rust contract says concurrent requests in the same group share one Cargo invocation. A shared invocation cannot simultaneously carry distinct per-run environment values; a concurrent request may write a different handoff or omit the required receipt. The verifier checks for both output files and fails closed, but concurrent staging/proof requests can fail spuriously. Invoke these two tests with `--no-merge`, and test two concurrent handoffs against distinct directories.

The 30-second staging argument bounds origin reachability only; it is not an overall verification timeout. No actual browser success or runtime failure was observed in this source-only preflight.

## Applied verification changes

The verifier now reports the Chromium save/reopen screenshot as a visual milestone. It announces the successful browser proof only after the remaining scenarios and the acadrust receipt pass. Both Cargo-backed verifier steps use the repo-supported `--no-merge` flag so each invocation retains its own handoff environment. The neutral verification fixture now distinguishes the two milestones and exercises a missing receipt. The previous runner failed the new checks in `20261228T011341414Z-84114-wt9ndn`. The updated runner and cancellation test passed six tests and 25 assertions in `20261228T011359416Z-84848-e79znl`. These tests cover orchestration; the production Chromium and acadrust run still needs the actual build.

The scheduler can also single-flight identical keys independently of the merge flag. The verifier now declares its three handoff variables through `SEMIO_CARGO_RUNTIME_INPUTS`, so the repository's Cargo fingerprint includes each actual handoff path. A test compared two distinct handoffs through the real repository runtime-input parser and environment stamp. The verifier and cancellation suite passed seven cases and 27 assertions in `20261228T011832881Z-276-uqlvcw`. The repository-managed Chromium executable was located with the same environment used by the browser suite in `20261228T011521758Z-89005-0gzooz`.
