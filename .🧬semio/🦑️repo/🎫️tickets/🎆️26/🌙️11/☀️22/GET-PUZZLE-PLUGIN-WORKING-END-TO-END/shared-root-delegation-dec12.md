# Shared-root delegation (sd12, 2026-12-12)

Lifts `RetainedDiff<T>` / `RetainedMutation<T>` onto a wrapper `W: SharedTypedRoot` (trait in `semio_framework_value::retained_clone`, `Typed`, `typed`, `typed_mut`, `from_shared_typed`, `forget_derived`).

## Code
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🌳️typed-root/🦀️.rs`, mounted as `retained::typed_root` from `🧳️retained/🦀️.rs`.
  - `TypedRootDiffApply<W, D>`: `RetainedDiffApply<W, D>` forwarding every method (including the defaulted ones) to `<D as RetainedDiff<W::Typed>>::Apply`. Sources: `RetainedCloneRef::project(0x7001, W::typed)` (stable identity). Commit: `typed_mut` or an invariant refusal with zero work before any write; `forget_derived` after.
  - `TypedRootMutationPreparation<W, M>`: same for `<M as RetainedMutation<W::Typed>>::Preparation`; requires `M: Mutation<W::Typed, Diff = <M as Mutation<W>>::Diff>` so the diff passes through untouched.
  - `typed_root_retained!(Root; diff D; mutation M)`: the two local impls per dimension (coherence forbids the blanket).
- Tests: `🌳️typed-root/🧪️tests/🦀️.rs` (mounted from `🧪️tests/🦀️.rs`), fixture `🌳️typed-root/🧪️tests/🧫️fixtures/🔣️.json`. Toy `Projection`/`Diff`/`Operation` are the existing retained fixtures; `Projection` gained a `RetainedClone` derive.

## Decision: caches that are not empty
A filled cache cannot be dropped without unquoted, unreceipted heap release. The adapter therefore never drops one: the only write path is `typed_mut`, and a root whose caches are filled must return `None` from `typed_mut` (same invariant refusal as a shared `Arc`, before any write). A fresh projected root has empty caches, so `forget_derived` after commit frees nothing. The framework trait doc only says "only while its Arc is unique"; its contract should add "and no cache is filled". The 2D wrapper `typed_mut` now checks `value` and `derived`.

## Laws (toy)
1. `lifted_flow_equals_plain_typed_flow_and_inverse_restores_original`: decision, preflight, inverse, commit through `Root` equals the plain `Projection` run and the JSON oracle; the inverse row applied restores the base.
2. `lifted_cancel_at_every_cut_closes_to_empty`: cuts 0..=40, lifted outcome equals plain, owners terminal-empty, drop heap (0,0), post untouched before commit.
3. `lifted_commit_refuses_a_shared_arc_or_a_filled_cache_before_any_write`.
4. One-short grants (each demand field reduced by one, and zero items) are issued before every turn inside the flow and must report default progress.
5. Heap requested/released equals receipt on every driven turn: enforced by the `drive`/`drive_reply` harness wallet (not separately re-asserted).

## Status
See the report for exact result lines.

## Result (sd12-3, framework)
`cargo test --locked -p semio-framework-replication-retained --lib typed_root`: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 1.05s`.

## 2D instantiation (written, run queued)
- `protocol::typed_root_retained!(Puzzle2dPlaySnapshot; diff Puzzle2dDiff; mutation Puzzle2dMutation);` at the end of the wrapper file; macro re-exported from `semio-framework-replication` (lib.rs line 248) and the os kernel `protocol` list (line 201).
- 2D `typed_mut` now refuses while `value` or `derived` is filled.
- Tests `🔬️unit/🌳️typed-root-lift/🦀️.rs` (included in the unit crate): `typed_root_lift_mounts_the_store_apply_factory_on_the_play_snapshot`, `typed_root_lift_refuses_in_place_writes_on_shared_roots_and_filled_caches`. Run: `🗑️generated/sd12-4.log`, queued on the shared compiler lane for 45+ minutes; not yet judged.
