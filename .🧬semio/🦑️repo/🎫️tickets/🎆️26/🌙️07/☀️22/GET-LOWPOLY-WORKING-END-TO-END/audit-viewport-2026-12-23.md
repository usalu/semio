## Lowpoly 3D viewport: interactivity audit (read-only)

**Verdict:** The gizmo and hover paths are solid. Everything around the gizmo is thin: no live preview for modelling ops, no numeric entry, no camera framing or ortho views, few shortcuts, no context menu, and no touch or accessibility work of its own.

**Path aliases** (all absolute):
- E = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`
- F = `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules`
- W = `F/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`

Lowpoly's edit mode has one Model window (E/✏️editor/🎭️modes/✏️edit/🦀️.rs:52-56). The framework's `World3dScene` contract is `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌐️world3d/🟦️.ts`, with `World3dPresentation` defaults at lines 6-20. Lowpoly's scene builder is E/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs:218-235.

### Implemented

- **Gumball move/rotate/scale.** One drag is one dispatch, one transaction and one history row (E/✏️editor/🎮️commands/🧲️transform/🦀️.rs:1-9). Relative leaves are built at lines 33-69. The framework's handle-drag state machine streams `delta` during the drag, commits once on release after movement, and does nothing for a click without travel (F/♾️infinite/🌍️world/🧲️handle-drag/🦀️.rs:123-139). The drag preview is published to every World3d pane sharing the controller (W/🧮️gumball-math/🟦️.ts, `setWorldGumballTransformPreview`).
- **Axis constraint.** Axis and plane handles come from the scene's `gumballConfig` (E/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs:99-110). Handle targets carry an axis line (F/♾️infinite/🌍️world/🧲️handle-drag/🦀️.rs:9-22, 161-170). Handle groups are toggled in E/✏️editor/🛠️options/🧲️gumball/🦀️.rs:1-6.
- **Hover.** Object and component hover reach the scene as `hoveredId` and `hoveredComponent` (E/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs:111-123; parsing at E/✏️editor/🧭️view/🦀️.rs:170-176).
- **Selection highlight.** Selected objects and components reach the scene as `ids` and `componentIds` (model/🦀️.rs:84-95, 178-200).
- **Granularity.** Object, vertex, edge and face are quick-rail buttons (E/✏️editor/🎭️modes/✏️edit/🦀️.rs:142-145), dispatched via `setInteractionGranularity`.
- **Snap, smooth, show-edges, sun.** Edit-mode quick-rail entries (edit/🦀️.rs:149-158). Sun is the shared framework builder (E/✏️editor/🛠️options/🌞️sun/🦀️.rs:11-14).
- **Status text.** A single string such as "Move · 3 vertices selected" (E/✏️editor/🎭️modes/✏️edit/🦀️.rs:128-138).
- **Camera orbit and grid.** Orbit controls and the grid come from the framework World3d host (W/🟦️.tsx:334-336, 369). Grid and axis gizmo default on in the presentation contract (World3d contract, lines 6-20).

### Partly

- **Rectangle and lasso selection.** The framework has both, with shift additive, ctrl subtractive and shift+ctrl invertive (W/🎯️marquee-and-bridges/🟦️.tsx:316-335; lasso at line 370). Lowpoly has no method toggle; its select options are only granularity and single/multiple (E/✏️editor/🛠️options/🗂️select/🦀️.rs:22-32). Whether the lasso path is reachable from the lowpoly UI is inference.
- **Snap.** A discrete `snap` command snaps selected vertices to `snapGrid`, default 0.25 (E/✏️editor/🎮️commands/🔷️mesh-edit/🦀️.rs:295-306; slider at E/✏️editor/🛠️options/🧲️snap/🦀️.rs:12-25). It is not wired into the gumball drag.
- **Touch.** The World3d host is `touch-none` with a gesture recognizer and touch-press hold (W/🟦️.tsx:165, 88, 551). Lowpoly configures nothing touch-specific.
- **Presence.** Lowpoly's presence stores camera position, target, FOV and paint utility only (E/✏️editor/👥️presence/🦀️.rs:23-28). Peer selection and hover ride the shared mesh interaction domain (model/🦀️.rs:61-64, a code comment). A peer's pointer is not drawn as a cursor; the framework publishes the ground hit point as the presence target (W/👆️pointer-and-drop/🔶️active-utility/🟦️.ts:180-195). Treating that as "no cursor sharing" is inference.

### Absent

- **Numeric entry while dragging.** None found in the gumball path (E/✏️editor/🎮️commands/🧲️transform/🦀️.rs). Typed commands such as `translate-selection dx dy dz` exist through the engagement input, but not during a drag.
- **Gumball grid snap.** The framework supports it (W/🟦️.tsx:512, `translationSnap={gridSnapEnabled ? gridFactor : undefined}`). The host defaults it to off (W/🟦️.tsx:368). Lowpoly's scene emits no LOD fields (model/🦀️.rs:218-235), so it stays off. Inference.
- **Live preview for extrude, inset, bevel and loop cut.** Each is a one-shot command taking utility-param defaults (E/✏️editor/🎮️commands/🔷️mesh-edit/🦀️.rs:27-31 extrude, 54-61 inset, 78-86 bevel, 104-111 loop cut). No gesture, no preview.
- **Tool parameters adjusting those ops.** The declared command args exist (E/✏️editor/📋️manifest/🦀️.rs:128-132), but no UI control: no options group for inset, bevel or loop cut. Only extrude and triangulate appear as possible engagements, with `shortcut: None` (edit/🦀️.rs:173-176).
- **Keyboard shortcuts.** Seven chords only: undo, redo, delete, backspace, duplicate, extrude (`e`), inset (`i`) (E/✏️editor/📋️manifest/🦀️.rs:173-179). None for granularity, gumball modes, snap, show-edges, bevel or loop cut.
- **Frame selection, frame all, standard views.** Lowpoly's only camera command is `setCamera`, a config write (E/✏️editor/🎮️commands/🎥️camera/🦀️.rs:16-30). The framework has auto-fit (W/🟦️.tsx:403-407), but lowpoly does not pass a framing command.
- **Orthographic.** None in the World3d host or the wgpu world module (grep). CAD has a per-pane projection option (`/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/☑️options/🎥️projection/🦀️.rs:1-2`).
- **Shading modes.** Show-edges and per-object smooth only. No wireframe, solid or textured switch. Procedural has `cycle-show-mode` (`/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔁️cycle-show-mode/🦀️.rs:12`).
- **Context menus.** Lowpoly has no context-menu declarations. The framework has a context-menu builder (F/🔌️plugin/🖱️context-menu/🦀️.rs), which CAD uses.
- **Accessibility.** No aria or keyboard help in lowpoly. The framework's World3d host has `aria-keyshortcuts` and a `role="status"` live region (W/🟦️.tsx:236, 257). The arrow-key grid helper `gridKeyIndex` (W/⌨️keyboard/🟦️.ts:17-28) is referenced only by its own test; World3dHost does not call it (grep).

### Available in the framework but unused by lowpoly

1. Context-menu builder (F/🔌️plugin/🖱️context-menu).
2. Grid snap in the gumball (`lod.gridSnapEnabled`, W/🟦️.tsx:368).
3. Marquee lasso and modifier chords (W/🎯️marquee-and-bridges/🟦️.tsx:316-335).
4. Framework reserved `clearSelection` and `selectAll` jobs (F/🔌️plugin/👷️job/🏛️reserved/🦀️.rs:272-278). Whether they bind to Escape and Mod+A for lowpoly is inference.
5. Arrow-key grid navigation (`gridKeyIndex`).
6. Auto-fit and framing.

### Gaps ranked by user impact

1. **No preview for extrude, inset, bevel or loop cut; no parameter controls except typed args.** Modelling ops are blind until committed. High.
2. **No numeric entry and no grid snap on the gizmo.** Precise placement is slow. High.
3. **No frame selection, frame all, standard views or ortho.** Navigation is hard on large meshes. High.
4. **Few shortcuts; none for granularity, snap or gumball modes.** Medium-high for power users.
5. **No context menu.** The framework builder exists. Medium.
6. **No wireframe, solid or textured switch.** Medium.
7. **Presence limited to camera; peer cursors not shared.** Medium for multi-user work.
8. **Single-string status.** Low-medium.
9. **Touch and accessibility unaddressed.** Medium, uneven across platforms.

Note: a tool error in this session asked me to file a blocker report. I did not, since it was outside this read-only task.
