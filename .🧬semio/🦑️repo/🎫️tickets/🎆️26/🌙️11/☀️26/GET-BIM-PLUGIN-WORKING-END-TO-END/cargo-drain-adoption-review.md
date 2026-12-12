# Cargo Drain Adoption Review

Frozen staged patch `cargo-failure-custody-stage.patch`: SHA-256 `f4faf99f6a4f91d2d3bcce07dab7ba061ead6869a7bd5254832825c210c39410`. All target paths below are relative to `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/`.

| Target | Current preimage SHA-256 | Staged postimage SHA-256 |
| --- | --- | --- |
| `🟦️.ts` | `f2020e46b961044c354cda5ebbecd839fb27f74f21859343e5c191f73c9e3c69` | `f54ee7e04f84e4d43ee5111c82e5bbfd155288a61e42ee0d27ffd29c29183216` |
| `🧬️schema/📣️diagnostics.json` | `94425a65d1591127a7508d12a4d459b6ec40d597285989ac28441f2ed2f447eb` | `8dbb61d837a0bc354f1a2fa342b3aab8cdf56972772cd012de8109d17afcf334` |
| `🧪️tests/🟦️.ts` | `185a4b31873cfaa74aaf5ef9cc49235966d763359da59d37b4fa82785c7c75a5` | `9c6e5e755c8eeab6069bb4682c8c73aff65aef9f03cb6f235a376568f8d87fe2` |
| `📜️diagnostics/🟦️.ts` | absent | `0084a418e8e4ade7a7e5514d43ef60e51343e3014294a36f0b867b759b1f25aa` |
| `📜️diagnostics/🧬️schema/🔣️.json` | absent | `b67153b14dbac49bf695d27f6965fc871c5e003581e373e776145fbba5191c97` |

Preimages and absence were checked in `20261210T062702620Z-89410-ewgfc8`; read-only patch check passed `20261210T062624194Z-81214-4xb54l`. Recheck immediately before a guarded application. The native owner is unchanged from the prior staged postimage; the writer helper is formatted with used record/receipt types. Canonical run ID validation is delegated to the existing `runDirectoryV1`. Bilingual wording says temporary lane log, and its existing assertion is staged accordingly.

Managed adapter fixture `20261210T062624206Z-81213-7b63xy` and independent AJV oracle `20261210T062631242Z-82359-ypgj3l` passed the formatted helper, nested run, path guard, failure/success/cancellation, noisy stderr and injected write refusal. It remains a fake child and mock lane, not the full actual owner or native image test. The changed existing suite assertion has not been run in the full registered 3 GiB fixture.

## Run reader gap

No registered normal run-report or replay path discovered in the repo CLI automatically opens the deterministic `cargo-failure-N.json` slots. `run-record/🟦️.ts` finalizes from bounded `output.log`, while `🚀️launcher/📦️packages/🐹️go/📜️run-record/🐹️.go` has its own `FinishRun`, and `run-record/🦀️.rs` has its own `Run::finish`/`settle`. `stage-run/🦀️cargo/🟦️.ts` extracts a run-log reference and process-output tail, not custody records. Thus wiring just one TypeScript finalizer would not cover normal managed native or Go-owned runs, and the capped log may omit the last pointer. The proof-only reader `cargo-failure-proof-reader.ts` is ticket-side and is not included in the production patch; no unused reader API or new CLI was added. A complete subsequent integration needs one schema-owned bounded reader/report contract, implementations or a shared report consumer for each applicable existing owner, tests for slot exhaustion/invalid records/log cap and the normal run-report surface. Until then, a human or existing file tool must explicitly inspect deterministic files in the managed run folder; automatic discovery and replay are not claimed.

Normal run retention and earlier limits (write refusal, pre-finalizer SIGKILL, same-user path swap, and full owner integration/typecheck) still apply. The patch is staged only and does not pin a Cargo lane or modify an active run.

## Production adoption at 06:28 UTC

The five guarded files are now in the shared worktree. The exact patch `f4faf99f6a4f91d2d3bcce07dab7ba061ead6869a7bd5254832825c210c39410` was independently reconstructed against all listed preimages without a Git mutation. The dry reconstruction passed `20261210T062750059Z-99976-cplxd8`, and the protected write with all five postimages rehashed passed `20261210T062807320Z-3847-2gux9h`. No path overlapped the active native replay's 31 required BIM/config pins. The browser publisher runs on its separate immutable source cut.

The live native Cargo owner and diagnostic adapter imported successfully in `20261210T062832184Z-9468-5y91b5`. The real existing diagnostic line-budget test passed with six assertions in `20261210T062912546Z-18259-kcc7cg`. A separate managed command imported the live adapter, sent a synthetic structured compiler error and late stderr linker error, wrote a canonical 360-byte run-owned receipt, and independently validated it against the adopted JSON Schema with Ajv. The receipt was `cargo-failure-0.json` in run `20261210T062939058Z-24192-c7wy1c`, SHA-256 `1d2eaba6e4570b8f358fd04e3dc751521c91beb55c3b708baaca84a7b3b3cdbb`. This extends the earlier managed fake-compiler and mock lane deletion tests to the live production adapter bytes.

Cargo failures in the managed native artifact path now get bounded records under their managed run while the old lane-local stream is labelled temporary. The full native owner failure path and cross-platform behavior remain unverified. Automatic record discovery through every existing run report or an already-capped output log remains open. Existing tests and build queues were left in place.
