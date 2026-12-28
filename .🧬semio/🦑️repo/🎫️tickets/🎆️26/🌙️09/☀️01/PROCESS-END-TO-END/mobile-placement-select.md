# Phone placement Select affordance

In a 390 × 844 touch context on the existing Prototype, arm `Generic Saw — Cut` via Catalogue's row-scoped `Place capability`, then close Panel. Workpiece's accessible `Utilities` button expands a group containing buttons `Select`, `Cut`, `Drill` and `Attach`. Tapping `Select` cleared the armed status, restored `Pick a tool in the Workshop, or a part to move it.`, and changed the Workpiece host's `data-selection-json.activeUtility` to `select`. No Workpiece touch or placement was needed. Run `20261228T080616509Z-30406-xy3tjo` exited 0; `mobile-placement-cancel-probe.ts` retains the probe.

This is an accessible two-tap way to leave placement; its wording is Select rather than Cancel. It establishes behavior in the older built Prototype, not an updated build or cancellation after a touch preview has begun. No product files were changed.
