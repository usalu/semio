# Member Carve Desk Check, 2026-12-04

Scope: staged `🗑️generated/m` file `…/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`. The live base sha256 is still `fc12ccaa…e981`, so no merge was needed. Read only; nothing was compiled.

## Issues found and fixed
1. `capture_genesis`: `if cx.stage()!="…"{cx.set_stage("…")}` has a tail expression of type `Option<TraceEvent>` (`StepContext::set_stage` returns it), so the `if` without `else` fails with E0308. Fixed with a trailing semicolon, as the original had. `stdio-member-carve-stage.py` (the `HELPERS` text) was updated to match.

2. `capture_genesis` had 8 parameters. Lints: `[workspace.lints.clippy]` sets `all = warn` (includes `too_many_arguments`, threshold 7), no `clippy.toml`, no `#![deny]`; the crate has no `allow` and none was added. The four retained fields are now one borrowed `GenesisFields<'a>` struct (5 parameters); the call site builds it with deref coercion from the `ManuallyDrop` fields.
3. Docstring emojis: the earlier six were reused in 18 to 380 files of the os modules. Replaced with emojis that occur nowhere in the store module or the value and job crates: hydration_stage 🪸️, check_open_authority 🪮️, open_replay_progress 🛼️, history_limits_envelope 🫎️, drive_active_retirement 🪠️, capture_genesis 🪏️, GenesisFields 🛖️. Fitness is weak for some, since the unused pool is small.

## Verified by reading definitions
- `MemberOpenDeclaration` is `pub`, `Clone + Copy`, in `semio_os_store_space_member::factory`; `F::OPEN_DECLARATIONS: &'static [MemberOpenDeclaration]`; `history_limits` is `Copy`. The new import has no clash.
- `persisted_document_hydration::Phase` is `pub`, `Copy + Debug`, non-generic; `RetainedPersistedDocumentHydration::{phase,active}` are `pub`.
- `StepContext`: `replacement_is_stale(&self,Option<ReplacementIdentity>)`, `is_cancelled`, `now_us`, `stage`, `fuel_remaining` take `&self`; `set_stage` takes `&mut self`. `record_member_step(_performed)` take `&mut StepContext`. `MemberOpenRequest::step_input(&mut self,cx)` and `copy_snapshot_chunk(&self,..)` match the calls. `MemberOpenFrame` is `Copy`.
- `artifact_retirement_box_close_step` accepts `&mut Option<Box<dyn ErasedSnapshotRetirement>>`; `&mut self.active` and `&mut self.genesis_pack` deref-coerce from `ManuallyDrop`.
- Borrows are disjoint (`request` from `genesis_request`, other fields passed separately); `replay_progress()` is evaluated before the borrow. No generic parameter leaks into the helpers. All helpers are private, with no futures or `Send` involved.
- Behaviour: demand, grants, cancellation order, diagnostics and the reject routing are identical. The only reorder: the `expect` on `genesis_request` now precedes `set_stage` (a panic-only invariant).

## Remaining compile risks
- Not type-checked; trait-object lifetime defaults and `Hasher::update` were checked only by reading and by the analogous original code.
