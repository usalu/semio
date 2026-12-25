# Cold mutation path audit (2026-12-25, reading only, nothing compiled)

Paths under `✳️any/🧬️schema/`. 59 files changed in live and `~/.frz/energy-tree`. Crates (prefix `semio-s-artifact-energy-model-`): diff, mutations, mut-{air-loop, battery, construction, enclosure, equipment-gain, fault, fenestration, infiltration, lighting-gain, load-center, material, model-simulation, people-gain, plant-loop, pv-system, refrigeration, shading, shw-system, solar-thermal, space, space-list, surface, surface-properties, ventilation, water-system, window-layer, window-layer-gas}.

Each fix is in the kind's `🔺️diff/🦀️.rs` (the check) and `↩️inverse/🦀️.rs` (no steps when refused).

| Question | Kind(s) | Changed |
|---|---|---|
| 1 undo | air-loop/add-terminal-zone, plant-loop/add-equipment | an index that unsorts the list is refused (undo of a later delete was refused) |
| 1 undo | construction/delete (inverse) | no steps when a window uses the construction |
| 1 undo | model/replace-airflow-network | empty inverse for no-op; unknown or repeated zones refused |
| 1 undo | fenestration/change-surface, surface/replace-vertices | polygon must stay in the host plane |
| 2 validate | create of: lighting-gain, equipment-gain, people-gain, material, solar-thermal, battery, infiltration, ventilation, pv-system, shw-system, glazing, gas, fenestration, fault, water-system, refrigeration, surface | numeric ranges and finiteness |
| 2 validate | create of: enclosure, space-list, space, shading, load-center; shading/replace-vertices | duplicate or blank names, repeated members, finite vertices |
| 3 load | — | no field lost by to_reference / from_reference |
| 4 text | native-cold bridges (mutations, diff) | code `mutation.native-bridge` had no text, now `mutation.invariant` |

## Open, needs a decision or the framework

1. **Refused edits show the wrong notice.** Every `mutation.*` code has EN and DE text, but `🏪️store/📬️paged-one-item/❄️cold-apply/🦀️.rs:229-234` returns a generic refusal and `🔌️plugin/…/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:222-233` turns it into `interactive-job.publication-stalled` ("could not be shown in time — try again"). Recommended: take the worst code from the preparation's `outcome_messages()` there.
2. **Rename cannot be undone** when the old name is blank or duplicate, which create allows: material, door, glazing, gas.
3. **`Fenestration.vertices_m`** is defaulted in the engine model but not in `StateFenestration` (`📸️snapshot/🧳️state/🦀️.rs:78`): a hand-written document without the key is refused on load.
4. **Large documents:** text parse has 16 MiB / 1,000,000 token limits that print does not; the bridge budget (`🌉️bridge/🦀️.rs:17`) is per whole call.
5. Doors are not mounted (no `Model.doors`); surface and construction delete must cover them when they are.
6. A row that already breaks the new ranges (from an import) can be deleted, but that delete cannot be undone.
7. No tests were added or run for the new refusals; TypeScript twins and native rules were not updated.
