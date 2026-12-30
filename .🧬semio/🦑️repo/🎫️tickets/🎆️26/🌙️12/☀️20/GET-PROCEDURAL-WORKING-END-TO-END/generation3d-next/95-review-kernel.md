# 🔍️ 95 review: framework Rust of the patch stack

`95-review-kernel.patch` stacks after `90-wire-*` and before `95-review-flow`, `95-review-generation3d`, `99-journeys`. The whole stack in that order applies with `patch -p1` to a scratch copy without failures. Nothing was compiled or tested.

## Fixed (would not build)
1. `semio-framework-diagnostic.workspace = true` in eight framework crates, the STEP geometry crate and the generation3d value crate had no `[workspace.dependencies]` entry: added to `🧰️framework/Cargo.toml`, the step and the generation3d workspace manifests.
2. generation3d `brep-intersect` still iterated the result of `intersect_curve_curve`, now `CurveContacts`. It reads `.hits` and refuses overlapping or unresolved contacts in English and German, so they are not dropped silently. A consumer for them is still open.
3. Test `a_helix_of_too_many_turns_states_the_tolerance_it_keeps` indexed the tuple of `curve_point_sync`.

## Fixed (wrong result)
4. `PLANE_SNAP` was floored at extent 1.0, so it was absolute for small loops; now relative to the loop's size.
5. The default deflection of a standalone curve sampled `0..1` or `0..2π` whatever the NURBS domain; now the curve's domain.
6. A curve/curve overlap on a circle or ellipse gave wrapped intervals (a whole turn as `0..0`); angles are now followed through the seam.

## Lock files needing refresh (`../refresh-locks.sh`)
The patches edit one line of the root `Cargo.lock` only. These locks list an affected package without `semio-framework-diagnostic`:
- `✏️s/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/Cargo.lock`
- `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📝️text/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock`
- `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock`
- `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock`
- `✏️s/🧑‍💻dev/💡️services/Cargo.lock`
- `✏️s/🧑‍💻dev/📐️cad/Cargo.lock`
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
- `🌎️hub/Cargo.lock`
- `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock`
- `🧰️framework/Cargo.lock`

`95-review-generation3d.md` names further ones for the editor panels crate.

## Seen, not changed
- `⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs` is declared by no module. The stack edits it, but it still matches `StageOutput::Solids`; declaring it would not compile. Delete it or port it.
- Funded tessellation paths (`funded_deflection`) still refuse a deflection that is not positive; the one-shot and job paths use the default.
- `with_notices` drops the item indices of notices that are already listed per item.
- The lowpoly and flow mesh callers discard the `MeshDecimation` returned by `decimate` at the call sites in `mesh-edit` and `operator-core`.
