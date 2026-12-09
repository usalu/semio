# Job receiving crate and manifest receiving: root causes and fixes

## Crate `semio-plugin-job-receiving` (3 pass / 7 fail, now 10 / 10)
Message "native decoding allocation exceeds original ceiling" was not the parser batch size. Three independent causes, found with allocation traces in the failing turns.

1. Native retirement receiving opened its scope with an empty floor.
   `StepContext::with_native_retirement_receiving` and `..._value` (`framework/modules/job/context/owned`) passed `G::default()` as the floor, so a held scope credit with zero capacity was reused for a close step whose quote named capacity (944 bytes of Source close). The allocation hit the ceiling of the held credit. Fix: floor is `Self::quote_floor(quote.0)`, the same rule the quoted and exact receiving entries already use. Fixes the 4 typed Pack tests, the transaction test.
2. `scoped` (forward native step, `job/receiving/steps`) opened its scope with `with_native_receiving_quoted`, which serves a held credit that cannot cover the quoted work (1,048,577 units); `OriginalEffectRun::begin` then refused forever (zero progress, 17 idle turns). Its quote is the whole indivisible need, so it now uses `with_native_receiving_exact` (tops up or waits). Fixes the provenance copies test.
3. `underfunded_admission_stays_pending...` starved the grant by exactly one item, but the settled quote is an upper bound (30 items quoted, 24 spent). The test now starves to half the funded items.

## Manifest receiving (`OriginalManifestCommandReceiving`)
The code lives in `semio-plugin-runtime-ops` and is exercised by crate `semio-plugin`, test target `owned-output`, feature `original-actor-context-testing`, test `original_manifest_receiving`. The manifest did not load under `--locked` ("cannot update the lock file") because `Cargo.toml` listed new repo-tooling members (agent-clients, workspace-cleanup, commands commit/os/cpp, doctor, fleet-status) before their `Cargo.lock` entries landed from another agent. No missing feature, renamed crate or bad path; no edit needed on my side. After the lock caught up the test ran green: 1 passed.

## Verification
- `claude-crate-test.sh` on job/receiving: 10 passed, 0 failed.
- `claude-crate-test.sh` on `semio-plugin` with `--features original-actor-context-testing --test owned-output original_manifest_receiving`: 1 passed.

## Files
- `framework/modules/job/context/owned/rs` (two call sites)
- `framework/products/os/modules/plugin/job/receiving/steps/rs` (`scoped`)
- `framework/products/os/modules/plugin/job/receiving/copies/tests/rs` (starved grant)

## Rebuild
The Puzzle component needs a rebuild: the fix touches `semio-framework-job-context` (shared by all receiving) and `semio-plugin-job-receiving`.
