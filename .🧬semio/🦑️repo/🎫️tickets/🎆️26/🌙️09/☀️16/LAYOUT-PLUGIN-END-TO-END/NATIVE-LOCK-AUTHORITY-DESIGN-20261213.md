# Native Lock Authority Design — 2026-12-13

## Evidence

`prepareCargoWorkspaceInvocation` calls `refreshCargoLockBeforeAdmissionV1` with the caller environment before spawning the preparation child. `repositoryCargoLockPortV1` forwards that environment to the actual owned Cargo command. The preparation helper clears wrapper variables only; root Cargo configuration still selects guarded compiler ingress. `repositoryCompilerLaunchEnvironmentV1` requires an issued, rechecked `compiler-workspace` storage reservation and cannot lawfully be called at this point without one. The existing lock test injects a port and does not exercise Cargo compiler discovery. No exact pre-admission compiler capability was established by the scoped source inspection. The installed repo reported a contract/schema mismatch and a reinstall in progress during this inspection.

## Test-first owner design

Before changing production code, add a language-agnostic fixture defining an actual nested standalone owner, its selected manifest, stale or absent lock receipt, and an expected ordered sequence: owner-issued authority, locked offline probe, optional offline workspace update, preparation, release. The fixture must include mismatched owner, expired or released authority, cancellation, and a compiler invocation other than the allowed version probe. Assert wrong owner, missing or expired authority, and non-probe compiler operations fail closed; verify cancellation releases ownership and leaves no success receipt. Compare observable Cargo lock output against a third-party Cargo invocation made under the same legitimate authority, using only the actual selected manifest. Test the real configured ingress and do not substitute a mocked Cargo port for the integration case.

Investigate whether the existing compiler-workspace admission can safely encompass lock refresh without a resource-order cycle or premature compilation; prove reservation lifetime, ownership and release using those tests. If not, design a distinct owner-issued, short-lived, manifest-bound lock-resolution capability consumed and validated by ingress, permitting only the exact compiler information probes Cargo needs, with no build or arbitrary compiler execution. Its issuance must bind the live resource control and selected owner, and its lifetime must be revoked on cancellation or completion. Do not invent environment tokens or direct unbound rustc fallback. Preserve registry offline and lock lease semantics. This is a proposed design, not proof that such an issuer exists or that its ordering is safe.

## Status

No production files were changed and no Cargo operation was executed. The targeted nested owner remains blocked until its authority design and actual ingress integration are proven. The test-first owner design is reported for review before any production edit.
