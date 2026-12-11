# WGPU Inspection ingress audit

The authored Layout Inspection panel is bound to body key `layout.play.inspection` and builds `layout-play-inspector.summary`. The browser journey asks for this same key. The failure screenshot shows the right panel itself absent, so a selector mismatch alone cannot explain the result.

The renderer trace `ui-doc ingress window=framework.panel.inspection generation=2 nodes=63` is emitted when the document status is vacant, immediately before `begin_document`. It does not show completion of node paging, reconciliation, resource gating, viewport layout, accessibility publication, or painting. No Inspection-specific finish/reconcile fault appears in the supplied console.

The shell's panel selection path opens a claimed leaf through `setActivePanelTab` and `reveal_dock_tab`; its normal `sync_dock_tabs` refresh retains visibility unless that anchor has no tabs. `noteShellCommand` is journaled when path or visibility changes, but the log alone does not establish which changed or whether the state survived. The live dock state, accessibility state and frame progress after ingress are needed to identify the failure. No production change is justified by the present evidence.

The desktop chrome walker calls `render_panel_step` only for an open anchor. That routine uses the anchor's active tab to fetch the panel document and runs the document until layout is accepted before drawing panel glass. Thus the observed Inspection ingress is evidence that the dock was open with Inspection active when that render began; a missing panel can follow a frame that has not yet passed accepted layout. Previously presented accessibility state may likewise be stale until a frame is published. This does not identify which subsequent phase, if any, stalled.
