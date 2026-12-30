# Door editor draft, 2026-12-29

`door-ui-draft.patch` is a reviewable **draft**, generated against the current live source by `door-ui-draft-generator.py`; it has not been applied to product code and is not release-ready. It mounts the detached door planner, registers the English/German typed command and utility, maps the selected upright wall to the working plane, adds hover and drag previews, and uses the existing direct-edit route. It deliberately requires an explicit wall ID for typed entry: the current direct reducer passes an empty selection, so promising a selected-wall fallback would be false. Command enum and ordered rosters append the new item. Width and height are required; omitted threshold is zero and offset centres.

## Required upstream contract before applying

* The model/scene owner must supply the actual `Door` family, `EnergySceneModel::doors`, `model_door_polygon`, `Aperture.kind`, and common opening validation used by the detached planner. Paired walls, overlap with **both** door and window families, containment, degenerate dimensions and non-finite inputs must be checked against the actual model. Preserve identity and exact area/height/sill/vertices.
* The native mutation bridge must convert the planned `ApertureKind::Door` into one door mutation batch and choose the selected host's **authored, valid** construction, or a separately explicitly authored and validated construction. It must check the model's real door-construction rule before emitting *any* changes; report a localized refusal if the host lacks a valid construction. Undo/redo must be one transaction. The detached `gesture-reduce/🚪️doors` implementation invents materials and constructs by localized display name; it must not be mounted or copied. This draft intentionally does not implement the bridge and must not be applied or presented as functional before it exists.
* Reconcile the current plan/tool rendering with the parent-owned geometry and any new scene type signatures. The draft's hover preview validates geometry only; assembly validity must also be surfaced by the integrated document boundary before commit. Review icon availability and shortcut conflicts. Wire localized refusal from the actual bridge. If construction cannot be validated during preview, communicate that distinction in the UI.
* Selection must be checked on release, not only on press: the draft cancels if the wall changes or the press was not held. Recheck that scene invalidation, Escape, undo/redo, and all pointer routes preserve this behavior. The planner's click dimensions are geometric defaults, not material properties.

## Test matrix for integration

Use `door-ui-geometry-fixture.json` as neutral input to production planner tests. Cases cover a rotated wall, floor and raised rectangles, outside right/top and exact area. Extend the same format with click clamping, floor-snap boundary, zero/negative/non-finite dimensions, a window overlap, a door overlap, two-sided wall conflict, missing/invalid assembly, valid authored host assembly, unavailable selection, changed selection mid-drag, Escape, drag preview, pointer click, and undo/redo. Test both English and German command definitions and refusals, registration parity, scene rendering and native mutations. JSON cannot represent non-finite numbers: specify these in test harness input instead. Keep operation-level tests for click and drag independent of typed command tests. Verify the unchanged authored construction survives commit; no new material or construction is created.

Independent geometry fixture check (not a product/planner comparison):

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/door-ui-three-oracle.ts'
```

Run `20261229T164512036Z-34455-3wxxfp` passed: Three.js independently checked four wall-plane area/containment cases. It validates fixture expectations only; the Rust planner, bridge, localized refusals and browser UI have not run against them. No native build or browser was launched. Generator execution `20261229T164455026Z-33655-emaafk` passed its exact-anchor assertions; this establishes a fresh draft, not compilation or semantics. A full integration test is required after the owning model and bridge land.
