# Retained Diff Diagnostic Scope

The Hub release log at lines 21696–21744 reported E0433 for three uses of `semio_framework_diagnostic::Severity` in `semio-framework-replication-retained-diff`. The live manifest still lacked a direct diagnostic dependency. `MutationMessage.level` already exposes that exact type, and its owning `semio-framework-replication-mutation` crate already has the dependency.

The mutation contract now explicitly re-exports `Severity`, and retained-diff re-exports that owned type and uses it for size accounting and preflight refusal. Its two Rust test modules use the same accessible type, including a new compile-time contract test asserting that the `MutationMessage.level` reference has this exported type. No Cargo manifests or lockfiles were changed, so the active Sourcing Cargo was not disturbed. The changes preserve the existing diagnostic values and preflight behavior.

The existing schema-validated language-neutral ordered-diff suite passed under managed Bun: 4 tests, 85 assertions, with SQLite as independent oracle. The new Rust test was authored before the implementation but not executed: a full Cargo build was intentionally avoided while the other Sourcing Cargo is active. The next Hub Cargo must verify the actual Rust compilation; this behavior suite is not evidence that it compiled.
