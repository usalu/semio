# Selection per surface

Read-only research by a Haiku agent; only the graph section was checked by the coordinator. OS = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Common

- The framework owns the selection. A plugin declares an `InteractionDefinition` per domain, binds it to windows (`window_kind_interactions`) and overrides `interaction_topology`; unknown ids are pruned.
- Every window and panel body reads `interaction.selection(domain).ids` and `interaction.hover(domain, channel)` from the same `InteractionView`.
- `interactionSelect` takes `domainId`, `targets` (JSON string of `{granularity,id}`), `merge` (replace, additive, subtractive, invertive, range) and `method`. `escape` clears, `mod+a` selects all.
- Undeclared domains fault on select and read as empty.

## Canvas2d (bitmap, grid2d)

- The host does not select. It sends `canvasPointerDown/Move/Up` with modifiers and world coordinates; the app answers with an `interactionSelect` effect.
- Example: fem 2D, `✏️editor/🕹️interaction/🦀️.rs`: `interaction_select_effect`, `selection_merge_mode` (shift additive, ctrl/meta subtractive, both invertive), marquee hits and `🖱️canvas-gesture` with `localDrag` for a local preview.
- Mark selection with `role: "overlay"` layers (draw, `🪟️windows/🖼️canvas`) or `layer.selected`; `name` and `text` paint labels.

## World3d (grid3d, wfc3d preview)

- The host dispatches select, hover and marquee itself once `domain_id` and `domain_granularity_id` are set on the scene. Selected and hovered ids go back through `selection_json`.
- Labels: `World3dAnnotationLayer` (`World3dLeader`, `World3dMarker`).
- Example: cad, `✏️editor/🎭️modes/✏️edit/🦀️.rs`, `world_selection_json`.

## NodeGraph (wfc2d, wfc3d graph windows)

- The host publishes select and hover only when `NodeGraphScene.interaction_domain` is set. Binding the domain to the window kind is not enough. Checked: `nodeGraphSelectionActionArgs` returns nothing without it.
- The published merge is always `replace`; the host passes the modifiers and a marquee to its graph session, which reports the full id set.
- Example: generation2d flow window. Per-scene fields: `selection`, `selection_granularity`, `highlighted`, `hover`, `status_json`.

## Inspector

- `PanelTabDefinition` with `PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID)`, `PanelGroup::Details`, registered with `.panel_tab_def(...)`, rendered with the domain's selected ids (forms).

## Tool runs

- `start_tool_run` does not read the selection. Read it in the retained command (`ArtifactOwnedToolJobInputs.interaction_state`, `ArtifactCommandInputs`), then hand the scope to the run.
