# Fix round 3: `engagementInput` / `setView` stall (`interactive-job.publication-stalled`)

No Rust build was run. Found by reading; the one edit was checked against the types it touches.
`F` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## What the two operations share
Not the lifecycle step and not the bim harness: both emit a **Presence** lane mutation.
- `engagementInput`: `keep_entry` pushes presence (typing) plus window transient (`🎮️commands/⌨️engagement-input/🦀️.rs`).
- `setView` on a plan window: `ctx.presence_out.push(ctx.presence.on_storey(..))` plus the window config mutation (`🎮️commands/🪟️set-view/🦀️.rs`, `plan_view`).
No passing bim gesture test and no passing bim test of any other kind publishes presence (they write artifact, window transient, interaction). Window config alone is fine (cad `🪟️window` ownership tests settle it with the same `settle_registered_typed_operation`). The bim harness (`🧪️tests/🧰️fixture/🦀️.rs:264,279`) drives exactly what every other plugin harness drives (`dispatch_original_fixture_command` then `settle_registered_typed_operation`, instance bound, `INTERACTIVE_COMPONENT`), so nothing is owed by the bim harness.
The bim app installs everything presence needs (`build_presence_store_one_item_preparation_factory` = `bounded_transient_preparation_factory`, `build_transient_local_root_retirement_factory`); a missing installation would be an immediate fault (`presence publication requires ...`), not a stall.

## Root cause (framework defect, two layers)
1. **The stuck step.** The presence publication is prepared by `Preparation::advance` in `F/🫧️transient/🧵️publication/🧬️native/🦀️.rs`. Phases 1 (source admission), 2 (projection admit) and 7 (projection take) opened their receiving effect with a hardcoded work reservation `with_allocated_effect(demand, 1<<20, ..)` (old lines 134-136). `OriginalEffectRun::begin` (`🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️authoring/🦀️.rs:64`) reserves `maximum_work + ORIGINAL_INVOCATION_WORK` from the receiving scope; when the scope cannot fund it, it answers `Ok(None)` and the preparation answers `Step::Blocked` (silent). The scope's work is the quote of `publish_mounted_typed_operation_unit` (`📬️typed-operation-unit/🦀️.rs`): `receiving_work = fuel.div_ceil(2).min(fuel - scope_work)`. The native fixture turn fuel is 2,000,000 (`🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json` `turnFuel`), so the scope holds about 999,973 work units, below 1,048,577. Under the host's 50,000,000 fuel the same call is funded, which is why the defect only shows in the fixture. The log numbers agree: fuel 1,999,946 and copy 1,040,938 (1 MiB minus the scope headroom copy, nothing spent) in the last wait note.
2. **Why it spins to 4096 instead of failing.** `Blocked` spends nothing in the store, but each publication unit opens a receiving scope that costs items and fuel, so `publication_unit_advanced` sees non-default progress and the pump continues. `publish_mounted_typed_operation_pump` (`F/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`) gates each unit on `cx.retained_grant().maximum_items`, which in the fixture is the 16,777,216-item caller stock, but the unit itself sees the loan narrowed to the 64-item turn (`with_retained_loan(remaining)`), so about 54 empty units run per host turn (64 minus the 10 items of scope headroom, `original_receiving_scope_headroom`) until the unit-level quote (`receiving_quote.maximum_items == 0`) reports `waiting on the turn grant cannot fund one receiving step (items, copy bytes, fuel) [0, 1040938, 1999946]`. That note is only the last symptom of the turn. Each turn leaves the witness unchanged, so the stall streak reaches the 4096 ceiling.

## Fix (framework, minimal, done)
`F/🫧️transient/🧵️publication/🧬️native/🦀️.rs`, `Preparation::advance` only: the three `1<<20` reservations are replaced by the owners' own exact quotes, the same ones every other caller of these owners uses (`advance_work_demand` at `🎒️pack/🔤️json/📥️decode/🪪️native-input/🦀️.rs:64`):
- phase 1: `None=>1<<20` becomes `None=>if admission.projection_result()==Some(false){1}else if ready{admission.take_output_work_demand().max(1)}else{admission.advance_work_demand()?.max(1)}` (the staged branch already used `projection_stage_quote(..).1`);
- phase 2: `let work=admission.work_demand(original)?.max(1);` (`RetainedOwnedProjectionAdmission::work_demand`, `🧬️retained-clone/⚙️engine/🔗️projection/🦀️.rs:31`);
- phase 7: `let work=admission.take_work_demand()?.max(1);`.
The scope of the edit is the shared ephemeral (presence and app transient) preparation; it fixes every plugin that publishes presence in a 2,000,000-fuel turn and changes nothing for 50,000,000-fuel hosts (a smaller reservation is funded wherever the larger was).
Choosing `cold_transient_preparation_factory` in bim would not help: the cold factory shares phases 0-2 and 7.

## Not changed (peer is editing that file; do not fight it)
`mounted-run-and-pump/🦀️.rs`: the gate should use the same loan the unit will see: `let phase_items = cx.retained_grant().maximum_items.min(semio_plugin_reactor_app::remaining_plugin_turn_grant(turn, *spent).maximum_items);`. It removes the 54 empty units per turn for any future `Blocked` and makes the cause visible after one unit; it is not needed for presence to work after the fix above.

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🫧️transient/🧵️publication/🧬️native/🦀️.rs` (updated). Created/removed: none. Peers' `[DEBUG]` lines untouched; none of mine added. No bim file changed.

## Unverified
- Not compiled. Types read: `with_allocated_effect(demand: RetirementDemand, maximum_work: u64, ..)`, `advance_work_demand(&self)->Result<u64,ValueError>`, `take_output_work_demand(&self)->u64`, `work_demand(&self, RetainedCloneRef)->Result<u64,ValueError>` (the ref is `Copy`, `admit` uses it twice), `take_work_demand(&self)->Result<u64,ValueError>`.
- The phases after 7 (3 replay-preparation begin, 4 step, 5 take root, then the presence store publish and ACK) were not reached by any evidence; if the next cycle still stalls, the new last wait note names the next step (the debug `no funded step` note in the pump already exists). Confirmation needs cycle tests `a_wall_is_typed_through_the_entry_field...` and `two_plan_windows_keep_their_own_storey...`.
- Shooting's `retained_camera_and_selection_publish_presence...` test goes through the same path and should turn green with it (or show the same later phase).
