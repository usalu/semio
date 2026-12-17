# Workspace Membership Reconcile

Fleet blocker: `engine-follow` (Rust) and `materialise` (TS) called a missing `reconcile_workspace_membership` / `reconcileWorkspaceMembershipV1`.

## Semantics (from `🔀️merge/🧪️tests/🧫️fixtures/🧭️membership/🔣️.json`)
- Applied to the clean 3-way merge of a `Cargo.toml`.
- In the `[workspace]` table only: a `members` entry that `exclude` also lists is dropped (exclusion wins, literal string match).
- Everything else is byte identical: other keys (`member-manifests`), other tables, a manifest without `[workspace]`, comments, CRLF. A dropped entry takes its whole line when alone on it, else its comma. Idempotent.
- No dedup (not in the fixtures).

## Files
- `🔀️merge/🟦️.ts`: `reconcileWorkspaceMembershipV1(bytes)`.
- `🔀️merge/🦀️.rs`: `reconcile_workspace_membership(&[u8]) -> Vec<u8>` (module `merge` of crate `semio-framework-replica-apply`, mounted in `🛬️materialise/🦀️.rs`).
- `🔀️merge/🧬️schema/🔣️.json`: `Membership` const (file, table, kept, excluded keys), `MembershipFixture`, `Reconciliation`, `Replay`.
- Tests: `🔀️merge/🧪️tests/🟦️.ts`, `🛬️materialise/🧪️tests/🦀️.rs`, independent Python oracle `🔀️merge/🧪️tests/🐍️.py` (line based, no shared code).

## Verification
- `bun test` merge tests: 11 pass.
- `cargo test -p semio-framework-replica-apply --lib`: 26 pass.
- `cargo check -p semio-framework-replica-engine-follow -p semio-framework-replica-apply --lib --tests`: finished, no errors.
