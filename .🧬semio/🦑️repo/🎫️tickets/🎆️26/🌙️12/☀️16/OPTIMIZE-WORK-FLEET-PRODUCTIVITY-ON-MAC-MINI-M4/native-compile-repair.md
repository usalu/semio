# Native Compile Repair (2026-12-20)

Check: from `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust`, `cargo check --offline --locked -j 3 --all-targets` with `RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check`.

## Errors that were stale (already landed by their authors)
- `shared_typed_root_projection` unresolved: macro now exported from `value/📽️projection/🔗️shared-root/🦀️.rs` (15:22) and mounted in `📽️projection/🦀️.rs` (15:33). Not reproducible.
- `AdmittedPeer::parent_fence`: now defined in broker `🔖️attempt/🦀️.rs:325` with a real check (settlement not closed, registry alive, parent book accepted, revision advances). Broker `cargo check --locked` passes (1 dead-code warning).

## Errors that were real and fixed
1. `E0592` duplicate `prepare_child` in `host-capacity/🎫️gate/📜️receipt/🦀️.rs`: two identical definitions (documented helper-based and older inline). Removed the older inline one; behaviour identical (`self.launch(minimum)` builds the same `child::Launch`).
2. `repo-cli-replica-verbs` used `libc`, `semio_framework_process_identity`, `semio_framework_replica_entry` (`📋️status/🏠️local/🦀️.rs`) without declaring them. Added path deps (and `libc = "=0.2.190"`, same pin as the store crates) to its `Cargo.toml` and the matching three lines to the package entry in root `Cargo.lock` (hand-added exactly as cargo lists them, no other lock change).

## Still failing (not fixed, design gap)
`E0599 parent_booking_authority` on `CommandScope` in `repo-capacity-command` (`host-capacity/⌨️command/🏃️run/🦀️.rs:238`), same call in `cargo/🛤️session/🤝️release/🦀️.rs:66` and `cargo/retained_test.rs:188`. The gate exposes only `CommandScope::parent_booking_observer() -> Result<Option<ParentBookingObserver>, ScopeError>` and `cargo-grant` defines `ParentBookingSource` returning `io::Result<Option<ParentBookingObserver>>`. A rename of the three callers is correct for those. However `cargo/🛤️session/🔖️attempt/🦀️.rs` (`reserve`) still expects `run_request::cargo::ParentBookingAuthority { current, supplemental }` and `broker::growth::native::CheckedSupplement::new(grant, spawn, attest)`; neither exists anywhere in the tree or in git history (`git log -S` empty). The author's supplemental-growth authority design is unfinished; completing it needs a decision on how the owned attempt gets its supplemental capacity port, so it was not guessed (`parent_fence` and growth must keep checking the parent).

## Verification
- Broker: pass.
- repo-cli closure: fails only on the above (plus whatever follows it in dependency order).

## 12-20 17:53: shared_typed_root_projection had no definition left

- **Cause:** agents on g1-m14 and g1-m02 repaired the same duplicate definition (E0428) at the same time. m14 removed the copy in `📽️projection/🔗️shared-root/🦀️.rs` (17:45:14), m02 published the projection root without its copy (17:45:59, c9f7cb0c32). `semio-framework-value` then failed with E0432.
- **Owner:** the macro lives in `🧰️framework/🔨️modules/🌱️value/📽️projection/🦀️.rs` (7395dc6e13), as `🧪️tests/shared-root-macro.test.ts` requires. `🔗️shared-root/🦀️.rs` (e42d7acb77) holds only `SharedRootProjection`.
- **Verified:** `cargo check` of `semio-framework-value` passes, `shared_root` 6/6, `shared-root-macro.test.ts` 1/1.
