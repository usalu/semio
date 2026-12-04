# Release Cargo Grant Custody

## Live request

On 2026-12-04 at 07:08:53 Europe/Berlin, the original public `repo --lang=en run repo-mcp:build:release` was still waiting for its initial memory grant. PID 73307 and its recorded birth time matched request `eFKRvH6MlvrHRNuw4mjt6g`. The process had one batch waiter, zero grants and no child process. The host reported 2,892 MiB available under warning pressure and zero reachable MiB under the budget evaluator. The two live grants belonged to unrelated command owners. The release had used about 16 seconds of CPU in about 16 minutes of wall time.

The request was 1,536 MiB fixed plus 2,048 MiB per job, with a minimum of one job and a preference for eight. Its smallest grant is 3,584 MiB. The host evaluator separately retains a 2,048 MiB floor. Eight jobs describe the preferred parallelism when capacity fits. The original process, authored budgets and scheduler state were left in place.

## Ownership trace

1. The repository build script asks for host capacity before issuing the script Original. The operation retains the `run` budget selected by native frontend recovery. The in-process invocation asks through the same gate with the carried grant. The gate verifies the grant against the process birth, boot and current owner, then returns an inherited handle without creating a waiter.
2. The exact `build:release` recovery target directly enters the release owner. Its artifact plan contains one Cargo producer, selected with `--bin repo`. The recovery `install` target has a different explicit child-publication route. The release reads or builds the Cargo scheduler helper under the same compiler store and issued control. A cold helper compiles its own crate and publishes its own receipt. A valid helper receipt skips that compilation.
3. The compiler capacity scopes manage CPU tokens. A nested compiler scope subdivides its parent's CPU tokens. The per-unit memory broker reads the full authenticated host grant as a ceiling. It subtracts observed non-rustc usage inside the physical and grant limits. An oversized unit can request only the difference from the existing grant. For example, a 4,096 MiB need under a 3,584 MiB grant adds a 512 MiB request, subject to normal host admission.

The live ledger and the owner trace show a single host-memory request. There is no evidence that the release is paying for the same compiler payload twice. This audit leaves the production policy unchanged. The fixed allowance is an authored estimate. These observations cannot establish the peak memory of a full release that is still waiting for admission.

## Verification

The language-neutral fixture drives the exact release selector through the real repository host gate with an isolated ledger and deterministic host samples. An independent SQLite calculation supplies the expected job count, grant size and growth delta. The test enters an issued Original, re-enters the build gate, subdivides the compiler CPU scope and runs a real locked offline Rust release compile using the pinned local Cargo and rustc. The resulting executable prints the grant ID present during compilation. The fixture checks rejected invalid grant carry, the absence of a nested waiter, a single grant while the compile runs and a drained ledger after exit. The growth cases test the policy decision without starting a separate live growth booking.

Bun 1.4.2 passed one test and 28 assertions in 1.99 seconds. The Cargo fixture verifies grant propagation through an actual child and leaves the pending production release untouched. [Neutral inputs](./release-grant-custody.json) [Verification script](./verify-release-grant-custody.ts)
