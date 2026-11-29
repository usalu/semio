# Split of `deleteSelection` into command `deleteSelection` (layers) and window action `deleteNodes` (armed node editing)

Plan only. Nothing is implemented. All paths below are relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/` unless noted.

## Why

`🎮️commands/✂️delete-selection/🦀️.rs` `plan` (line 14) is one function that branches on the active utility: `nodes = utility == "editNodes"` (line 15) deletes the selected path points (`PathEdit::DeletePoints`, lines 41-55), every other select utility deletes layers (line 57), and any other utility returns an empty emit (line 16). One keybinding pair (`🛂️manifest/🦀️.rs:565-566`, `delete` and `backspace` to `deleteSelection`) therefore has two meanings that depend on hidden state. The split makes the two meanings two declared things: a document command (layers) and a window action (nodes, available only while node editing is armed), and lets the Delete key pick by utility in the manifest instead of inside the handler.

## Target shape

| Thing | Kind | Id | Input | Available when |
|---|---|---|---|---|
| Delete layers | command, category `document` | `deleteSelection` | none, reads the framework layer selection | at least one selected layer |
| Delete nodes | window action (canvas window) | `deleteNodes` | none, reads the layer and point selection | active utility `editNodes` and at least one selected point |

Delete and Backspace choose by utility: `editNodes` runs `deleteNodes`, every other utility runs `deleteSelection`.

## File and line plan

1. `🎮️commands/✂️delete-selection/🦀️.rs`
   - Keep `DeleteSelection` (line 12, keyword `delete-selection`) and give it `plan_layers(document, ids)` = the layer branch of today's `plan` (lines 57 and 63-70, with the `selectDirect|selectMarquee|selectLasso|transformMove` gate at line 16 removed: a command does not depend on a utility). The empty-selection and capacity guards (lines 17-18, 4096) stay.
   - Move the node branch (lines 15, 18 point guard, 22-26 `references`, 41-55 `DeletePoints`, 66-67 point selection effect) to a new module `🎮️commands/⌫️delete-nodes/🦀️.rs`: `DeleteNodes` (keyword `delete-nodes`), `plan_nodes(document, ids, point_ids)`. Both files keep the shared walk; extract the layer walk (`stack`, `editable`, `ancestor_selected`, capacity counter, lines 28-47) into a private helper in `delete-selection` used by both, so repeated code stays close.
   - `handle` of each reads `session.interaction.ids` and `.points` (line 69) and no longer `session.active_utility_id`.
2. `🦀️.rs` command table (the `app_commands!` block): line 123 keeps `"deleteSelection" as "delete-selection"`; append `"deleteNodes" as "delete-nodes" => delete_nodes::DeleteNodes` at the END (binary ordinals, never reorder), plus the `use` at line 24.
3. `🎮️commands/🦀️.rs`: `pub mod delete_nodes;` next to `delete_selection`.
4. `🛂️manifest/🦀️.rs`
   - line 331: replace `.action_with(ActionDefinition::bounded_catalog("deleteSelection", ...))` by `.command(CommandDefinition::bounded_catalog("deleteSelection", "Delete Selection"/"Auswahl löschen", "document", ActionKind::Mutation))` (same pattern as `addLayer` at line 238); keep lines 337-338 (`action_audience`, `action_interactive_job`) renamed to the command forms the peer used for `addLayer`.
   - new after it: `ActionDefinition::bounded_catalog("deleteNodes", "Delete Nodes"/"Knoten löschen", ActionKind::Mutation)` as a window action of `DRAWING_PLAY_WINDOW_CANVAS` with availability gated on the active utility `editNodes` (the field the manifest already uses for utility-scoped actions, see `window_kind_utilities` at lines 515-518) and `use_when(["delete the selected nodes", "remove the selected anchor points"])`.
   - lines 565-566: replace the two flat bindings by utility-scoped ones: `delete` and `backspace` to `deleteNodes` when the canvas utility is `editNodes`, otherwise to `deleteSelection`. If the builder has no utility-scoped keybinding yet, add `.keybinding_when_utility("editNodes", ...)` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🎬️actions-commands-and-tools/🦀️.rs` (the keybinding table lives there; no flat fallback may remain, one shared flat binding is the defect).
5. `🧾️bounded-commands/🦀️.rs`: add `"deleteNodes"` to `DRAWING_BOUNDED_TOOL_IDS` (line 15, next to `"deleteSelection"`) and a publication contract `{ tool_id: "deleteNodes", lanes: [Artifact] }` next to line 69.
6. `🔏️proof-catalogs/🦀️.rs` line 99: add `"deleteNodes"` beside `"deleteSelection"`; `🧪️tests/🧫️fixtures/🧪️publication-authority/🔣️.json` (plugin root `🧪️tests/`) gets the route row.
7. TypeScript mirror: `🎮️commands/✂️delete-selection/` has no `🟦️.ts`; add `🎮️commands/⌫️delete-nodes/🟦️.ts` only if the other commands carry one (they do for `import-image`); regenerate the owner descriptor pair with `describe` after the restage.
8. Terminology/labels: add the two labels in `🗣️terminology/` (en "Delete Nodes", de "Knoten löschen").

## Laws

Existing, to retarget (`🎮️commands/✂️delete-selection/🧪️tests/🔬️unit/🦀️.rs`):
- `multi_path_deletion_preserves_style_and_is_reversible` (line 25) and `removing_every_anchor_removes_the_empty_path` (line 41) move to `⌫️delete-nodes/🧪️tests` calling `plan_nodes`.
- `deletion_refuses_stale_or_locked_selection_atomically` (line 48): split by branch, one copy per command.
- `layer_deletion_normalizes_ancestors_and_respects_tool_context` (line 62): rename `layer_deletion_normalizes_ancestors`, drop the tool-context assertion (a command ignores the utility) and add the new law below.

New:
- `delete_selection_deletes_layers_under_every_utility`: the same selection yields the same one `delete-layer` set under `selectDirect`, `selectMarquee`, `selectLasso`, `transformMove`, `editNodes`.
- `delete_nodes_is_empty_without_points_and_ignores_layers`: with layers selected and no points `plan_nodes` is empty; the layer set is untouched.
- `delete_key_picks_by_utility`: manifest law over `🛂️manifest` keybindings: under `editNodes` Delete and Backspace resolve to `deleteNodes`, under every other canvas utility to `deleteSelection` (extend `🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`, which already enumerates utility ids at line 130).
- `delete_nodes_unavailable_outside_edit_nodes`: availability law next to it.
- `🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`: add `DrawingCommand::DeleteNodes(...)` to the `every_command` fixture (line 54 area) and the wire keyword list; ordinal law keeps `deleteNodes` last.
- Concurrency: `delete_selection` and `delete_nodes` each join the bounded-tool coverage in `🧾️bounded-commands` (the existing coverage law enumerates `DRAWING_BOUNDED_TOOL_IDS`).

## Journey rows (`journey-tools-keyboard-28.mjs`, en and de)

Existing rows `Delete removes selection` and `Backspace removes selection` stay (selection tools, layer deletion, keyboard path) and keep asserting layers minus one. Add:
1. `Delete under editNodes deletes the selected node`: pen path with three points, `editNodes`, click the middle node, Delete; assert layers unchanged, the canvas digest changes, one mod+z restores the digest (geometry only changes).
2. `Delete under editNodes with no node selected does nothing`: select the path with a select tool, switch to `editNodes` without clicking a node, Delete; assert layers and digest unchanged (layers are not deleted by the node utility; this pins the old branch behaviour that `deleteSelection` must not reintroduce).
3. `deleteNodes is absent outside editNodes`: with `selectDirect` active the window action row for `deleteNodes` is dim or hidden; with `editNodes` it is enabled.
4. `deleteSelection command from the footer`: open the command panel (category document), run Delete Selection with two layers selected; assert layers minus two (command path, not the key).

## Order of work and risk

1. Rust split plus manifest (steps 1-6), laws green natively in one serial run.
2. Keybinding resolution by utility (step 4, third bullet) is the only framework touch; confirm whether the builder already has a utility-conditioned binding before editing it.
3. Restage, regenerate the descriptor, run the four journey rows.
Risk: the key must never delete layers while a node is armed; law `delete_key_picks_by_utility` and journey row 2 pin it.

## Update: keybinding scoping answered, patches prepared (unapplied)

### Can a keybinding be scoped to the active utility? No, not today

- A keybinding is `{ keys, controller_id, action }` (`KeybindingSpec`, `🏗️builder/🧩️app/📐️specs-and-validators/🦀️.rs:187`), built by `.keybinding(keys, action)` (`🪟️window-kinds-and-panels/🦀️.rs:160`) into the manifest `Keybinding { keys, action }` (`🔨️modules/🛂️manifest/🧭️address/🦀️.rs:18`, TS twin generated in `🤖️generated/🪪️manifest/🟦️.ts:793`). There is no utility field.
- Host resolution (`📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`, the loop over `keyApp.keybindings`): the first binding whose chord matches wins, then `routeAppKeybindingV1` (`⌨️window-scope/🟦️.ts:94-99`): a bound id that is a declared command dispatches app-wide with no window; an id that is a window action goes to the window kind that declares it (focused, then hovered, then first in layout order). `activeUtilityByWindowIdRef` is read only by the Escape branch (`:90`), never to choose a binding.
- Other apps: none scopes a key by utility. `delete`/`backspace` bind one flat id (`note`, `puzzle/3d`, `puzzle/5d`, `process3d`: `.keybinding("delete", "deleteSelection")` or `removeSelectedStep`) and the handler decides from its own state; Draw's `deleteSelection` does the same with `session.active_utility_id` (today's `plan`). Draw's own `canvasEscape` is the only handler that looks at the armed utility, and it does so inside the guest.
- So "Delete picks by utility" in the manifest needs a framework change: `keybinding-utility-scope.patch`.

### `keybinding-utility-scope.patch` (framework, separate, unapplied; `patch -p1 --dry-run` is clean)

Reason: one chord must be able to mean two actions under two utilities, and the same-id rule (an id is never both command and action) rules out one flat id that dispatches to either. Content: `Keybinding.utilities: Vec<String>` (default empty, serde/value default) and `KeybindingSpec.utilities`; builder `keybinding_in_utilities(keys, &[utilities], action)`; the five `Keybinding {…}` constructions in `🏗️try-build-definition` get `utilities`; TS generated type; `keybindingUtilityScopeAppliesV1` in `⌨️window-scope/🟦️.ts` (empty list = every utility; a scoped binding never fires while the armed utility is unknown); the React keydown loop skips a binding whose scope does not apply (armed utility = `activeUtilityByWindowIdRef[focused window]`, else the window kind's `initialUtilityId`); a TS law next to the window-scope laws (CRLF file, line endings kept). Not in the patch and required before it ships: the wgpu shell's Rust keybinding matcher (`🐚️Shell/🎯️targets/🧊️wgpu/…`, same loop), regeneration of the TS manifest type and every plugin descriptor (`describe`), and a `Keybinding` field in any hand-built manifest fixture. Risks: it changes the manifest wire (new field, defaulted, older descriptors still decode); two bindings of one chord are first-match, so order in the manifest matters (scoped before unscoped); a command-routed binding takes the armed utility of the focused window, not of the window that would own it.

### `delete-selection-split.patch` (Draw, unapplied; dry run clean; needs the framework patch to build)

14 files, 359 lines:
- `delete-selection/🦀️.rs`: `plan_layers`, `plan_nodes` over one `plan_walk` (no utility gate); `handle` reads only the layer selection.
- new `delete-nodes/🦀️.rs` (command struct `DeleteNodes`, keyword `delete-nodes`) and its mount in `🪜️commands-2` and `🎮️commands/🦀️.rs`; new law file and its mount in the companion crate.
- `🦀️.rs`: `use` and the LAST row of `app_commands!` (binary ordinals append-only): `"deleteNodes" as "delete-nodes"`.
- manifest: `deleteSelection` becomes a `CommandDefinition` (category `document`, en and de labels and descriptions, `use_when`); `deleteNodes` is a window action (labels "Delete Nodes" / "Knoten löschen", audience Input, interactive job Migrated); Delete and Backspace bind `deleteNodes` under `editNodes` and `deleteSelection` under `selectDirect`, `selectMarquee`, `selectLasso`, `transformMove`; no unscoped binding remains; `deleteSelection`'s `action_audience` is dropped because it is no action any more.
- `🧾️bounded-commands`: tool id and publication contract for `deleteNodes`; `🔏️proof-catalogs` id; publication-authority fixture route (right after `deleteSelection`, same order as the Rust list).
- laws: the four existing `delete-selection` laws retargeted (`plan_nodes`/`plan_layers`), one new (`layer_deletion_and_node_deletion_never_do_each_others_work`); `every_command` and wire-keyword rows for `deleteNodes`; `delete_keys_pick_by_utility_and_no_id_is_both_command_and_action` in the utility laws (also asserts no unscoped Delete binding and that no command id is an action id).
- `journey-tools-keyboard-28.mjs`: four rows (Delete under editNodes deletes the node and keeps the layer, with undo; Delete under editNodes without a selected node deletes nothing; `deleteNodes` dimmed under `selectDirect` and enabled under `editNodes`; the `deleteSelection` command from the command panel deletes two layers).

Behaviour change to accept: Delete under `pen` or a shape utility no longer deletes the selected layers (no binding under those utilities; before, the handler returned nothing for them, so the key was a silent no-op). Not run: nothing was built or tested; the new journey rows need the restage and the framework patch.

## Decision update: the simple route (supersedes the two patches above)

The coordinator chose no framework change, no `deleteNodes` action and no behaviour change. `keybinding-utility-scope.patch` is kept only as the note `keybinding-utility-scope.NOT-PLANNED.note`. `delete-selection-split.patch` is rewritten (132 lines, 4 files, `patch -p1 --dry-run` clean, unapplied):

- manifest: `deleteSelection` becomes a `CommandDefinition` (category `document`, en and de label "Delete Selection" / "Auswahl löschen", en and de description, `use_when`); its `action_audience` goes (it is no action); Delete and Backspace keep their flat binding to the same id; handler, command table row, publication contract, proof row and fixture row are unchanged (same id).
- Does a command still receive the armed utility? Yes, verified from source. Host: one `dispatchViewState` goes to both branches (peer). Guest: `dispatch_command` (`🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:256`) takes the same `ActionMeta.view_state` as actions; the bounded input builds the session with `drawing_active_utility(view)` (`🧾️bounded-commands/🦀️.rs`, `session = DrawingSession::new(active_utility, …)`), and `drawing_active_utility` is `ViewModel::contextual_utility` (`🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs:258-265`): the view's `window_id`, else its `focused_window_id`, else the flat `active_utility_id`, else the default. It reads the view, never the action address. Draw's handler therefore resolves the window the same way for command and action.
- laws: `delete_follows_the_armed_utility` (editNodes deletes the selected anchor and keeps the path; selectDirect, selectMarquee, selectLasso and transformMove delete both layers; pen, the shapes and trace delete nothing, unchanged), `two_windows_with_different_armed_utilities_delete_different_things` (window "nodes" armed `editNodes`, window "select" armed `selectDirect`; addressed window, then focused window, picks the utility; the same selection deletes a point through one view and the layers through the other), `delete_selection_is_a_document_command_and_no_id_is_both_command_and_action` (also pins Delete and Backspace to `deleteSelection`).
- journey: Delete under editNodes deletes the node and keeps the layer (with undo); the `deleteSelection` command from the command panel deletes two layers.
- Note on the requested law "under pen/shape/select deletes layers": under pen and the shapes today's handler deletes nothing; a law that they delete layers would be a behaviour change, so the law pins the current behaviour (select family deletes layers, drawing utilities nothing).
- Open, not mine: the temporary entry in `verb-scope-decisions.md` is to be dropped only after this patch is applied; the coordinator is told then. The puzzle 2d/3d/5d `deleteSelection` commands were not compared (read-only budget); they bind the same flat id.
