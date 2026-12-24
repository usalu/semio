# 🔭️ View, visibility and clipboard commands (2026-12-24)

Nothing was compiled or run. "read" = checked in source; everything about runtime behaviour is assumed.

## Design and state classes

| State | Where | Class |
|---|---|---|
| display mode, pick filter, section plane, isolation, framing request | `CadWorldWindowConfig.view` (`CadWindowView`) | persisted local, per window |
| camera (standard views, zoom) | window config (existing) | persisted local |
| hide, lock | object `visible` / `locked` in the pane model | persisted shared, one history edit per command |
| clipboard | framework workspace clipboard | ephemeral local |

- **Standard views** reuse the framework projection (`world3d_projection_pose`; orthographic cardinal views, axonometric isometric).
- **Zoom to all / selection** reuse the existing `fit_json` lane: the guest computes world bounds, bumps a revision, and publishes the camera with `projectionFrame: preserveCamera` so neither renderer reframes the whole content. The request lapses when the pane's object set changes.
- **Display modes** use the selection lane's `showEdges` and `shading`, which both renderers already read.
- **Section** uses the framework lane `modelling_options.section` with `cap`. Read: React clips with a stencil cap, wgpu clips with `section_clip` and `append_world3d_section_cap`. So both cap the cut. Slider plus forward/back/flip move it.
- **Pick filter** uses `modelling_options.pick_filter` (objects, faces, edges, vertices).
- **Isolate** is local (ids hidden in this window; new objects stay visible). **Hide selected / others / show all** and **lock / unlock** are document edits. "Show all" also ends isolation.
- **Show all, hide others, unlock all** act on the invoking window's pane model; hide/lock selected act on the selection.

## Clipboard

Before this change (read): CAD declared no clipboard media type, so `editor_clipboard_emit` emitted nothing and `mod+x` could not delete. CAD's `build_reserved_tool_job` override also never admitted the framework clipboard work.

Now: `clipboard_media_type`, `copy_fragment`, `cut_fragment`, `cut_emit`, `paste_emit` are implemented and `admit_editor_clipboard` is called.
- Cut takes exactly the unlocked (object and layer) selected objects it removes. The fragment is built first; unportable geometry or more than 1 MiB refuses the whole cut, so nothing is removed. Removal and paste are each one undo step.
- The fragment holds each object raw and in portable form with its topology (reusing `export_spatial_json`), so a paste into another pane or document births its own brep child. Fresh ids; lands in the focused window's pane; in place, or offset like a duplicate when the source still stands; honours `PastePlacement`; selects what it pasted.
- Not carried: layer definitions, tree nodes, relations. A layer id unknown in the target stays on the object.

## Undo, redo, history

Read: the framework adds `undo` (`mod+z`) and `redo` (`mod+shift+z`, `mod+y`) to every editor and turns command chords into keybindings (`try_build_definition`). Its history panel is added to every app. No change needed; the key press itself is not verified.

## Access

Palette (select arguments for view, mode, filter, section), context menu (submenus Clipboard, Visibility and lock, View; selection rows disabled with a reason), window options (Display, Section, Pick filter), EN and DE.

Keys: `mod+alt+1..7` views, `mod+alt+0/9` zoom all/selection, `mod+alt+s/g/w/x` display, `mod+alt+t` next pick filter, `mod+alt+k/r/]/[` section on-off/flip/forward/back, `mod+alt+o` (`+shift`) isolate/end, `mod+alt+n` (`+shift`) hide selected/others, `mod+alt+a` show all, `mod+alt+l/u` lock/unlock, `mod+alt+shift+u` unlock all. Read: no duplicate within the CAD manifest. Not checked against OS or browser chords, or against AltGr/Option characters on German and macOS keyboards.

## Files

New:
- `ANY/✏️editor/🎮️commands/🔭️view/🦀️.rs`, its `🧪️tests/🔬️unit/🦀️.rs`
- `ANY/✏️editor/🎮️commands/👁️visibility/🦀️.rs`
- `ANY/✏️editor/🎭️modes/✏️edit/☑️options/👁️view/🦀️.rs` (another session has since added `snaps` to it)
- `ANY/✏️editor/🧰️kit/📋️clipboard/🦀️.rs`
- `ANY/🧪️tests/🧫️fixtures/🔭️view-commands/🔣️.json`, `ANY/🧪️tests/🔭️view-commands/🟦️.ts` (three.js oracle)

Edited: editor `🦀️.rs` (command rows), `⌨️command-from-action`, `🧵️retained-command-tools`, `🪟️editor-and-interaction-scope`, `🧭️app-manifest`, `📣️fault-notices`, `🎚️config`, `🧰️kit`, `🎭️modes/✏️edit/🦀️.rs`, the four window files, window `🎚️config` with its four schema twins and fixture, `🎮️commands/🦀️.rs`, dispatch fixture `every_command`, `🗄️retained-jobs` fixture.

Framework (small): `WorldSelectionState.pick_filtered` in `OS/♾️infinite/🌍️world` (components, scene bridge), so lifting the filter in wgpu restores whole-object picking.

## Untested or open

- Compile, all tests, both renderers, the real clipboard round trip.
- No test drives copy, cut, paste or the hide/lock commands against composed children; only the view math and flags have a fixture test.
- The TS oracle is not wired into a runner.
- `🗄️retained-jobs` fixture: its counts were already behind the other sessions' routes (39 vs 43 admitted); I added only my 14. The retained route law will fail until all owners' routes are listed.
- wgpu (read): the fit lane re-arms when the scene camera changes, so after orbiting a zoomed view it may snap back to the framed bounds. The pre-existing content fit has the same path.
- React: picking on clipped-away geometry is not verified in either renderer.
- wgpu shaded-without-edges and wireframe outline behaviour depend on the mesh carrying edges; not verified.
- The TypeScript engine was not touched.
