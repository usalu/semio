# Hermetic Rust Host Lock Seeding

## Cause
`materializeRustHost` wrote only `Cargo.toml`, so the first refresh resolved the host lock from scratch offline. The only carried `serde 1.0.229` is yanked, and a fresh resolution never selects a yanked version. Cargo keeps a yanked version that an existing lock pins.

## Change
- `🧪️test/🖥️host/🏗️materialization/🟦️.ts`: new `seedRustHostLockV1` copies the `Cargo.lock` of the nearest workspace of the first host path crate (sut, subject packages, oracle packages, test host) into the host directory. It runs whenever the host manifest is new or changed, with a root `Cargo.lock` fallback. An unchanged manifest keeps the already pruned lock.
- A seeded lock is a superset, so the minimal offline `cargo metadata` refresh prunes it. The path-only rule used to demand identical registry entries and would have refused the prune. The rule is now: every registry or git entry after the refresh was already pinned before it. This applies to TypeScript (`cargoLockPathOnlyV1`), Rust (`locked_arguments::path_only`) and the Python oracle. Schema reasoning text updated.
- Tests:
  - `locked-arguments/🧪️tests/path-only.json`: "registry crate removed" is now "registry crate pruned" and passes; two vectors added (yanked version pinned plus unused crate pruned: pass; pruned seed gaining a different version: refused).
  - `🧪️test/🧪️tests/🌱️rust-host-lock-seed/🟦️.ts` with fixture `🧫️fixtures/🌱️rust-host-lock-seed/🔣️.json`, registered in `📋️project.json`. It uses real cargo and a local registry whose only version is yanked. A fresh offline `generate-lockfile` fails with "yanked". The seeded lock then resolves offline, keeps the pinned yanked crate and prunes the unused one. The path-only rule accepts the result and a second seed leaves the pruned lock alone. This test passes.
- Existing lock-argument tests pass, including the Python oracle parity. One unrelated `📸️immutable` test needs `SEMIO_TEST_ARTIFACT_DIR` and fails when run bare.
- Limitation: only one workspace lock is seeded. Crates from other workspaces that add registry entries are resolved offline or refused.

## Build and install
The native release build succeeded (`cg.sh`). `repo run repo-mcp:install` exited 0. Its closing graph-service start reported "Case-sensitive host filesystem required for a directory partition", and the log says the first `repo` call restarts it.

## End-to-end verdicts (`repo test-file`)
| Case | Verdict |
|---|---|
| blockers/🗃️report-confirm-dedupe | passed (6 pass) |
| blockers/🏅️ranking | passed (3 pass) |
| blockers/⚖️triage-resolve-lifecycle | passed (3 pass) |
| blockers/🧾️schema-conformance | passed (6 pass) |
| blockers/🛡️replay-validation | passed (3 pass) |
| hooks/🔀️native-event-normalisation | passed (8 pass) |
| hooks/🖨️hook-result-formatting | all 12 scenarios passed, parity 6/6, but the verdict is FAILED |

The `🖨️hook-result-formatting` failure is `Directory partition capacity exceeded` (`EDQUOT`, from `nativeDirectoryCapacityRefusalV1` in the native-build directory storage). It was raised in the bun test process after the scenarios ran. A rerun failed the same way after 4 s. This is a fixed-size directory-partition quota refusal, not a Cargo lock problem. Disk has 226 GiB free. The fix is to reclaim idle state in that partition, for example with cache GC, and rerun. I did not do this.
