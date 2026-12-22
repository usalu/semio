# Area "tools", 2026-12-22

E = `…/🪆️subsets/✳️any/✏️editor`. Nothing below is compiled or run: Rust is built centrally and this area may not run cargo. Only JSON files were parsed.

## Built

- Clipboard (`E/📋️clipboard`): mod+c/x and menu copy/cut/paste through the platform port (four hooks in `E/🖥️play-app`), session clipboard in process memory, not persisted. mod+v arms the `paste` tool (ghost follows the snapped pointer, places on the window's storey until Escape). Paste in place mod+shift+v, duplicate mod+d, select all on storey mod+a (replaces the framework select-all, which only selects the first granularity of a domain), select all of type shift+a. App chords are suppressed by the shell while a text field has focus.
- Copy to storeys: command `copyToStoreys` (listed storeys, or one up / all above / all others), one history row. No new mutation: placing is modify::duplicate, restorey, then the cascade inverse, so the result is plain `create-*` mutations.
- Roof type: new mutation `set-roof-type-of` (`🧬️mutations/🎪️set-roof-type-of`, crate mut-any-191, binary tag 608, proto tag 609), writable `roof_type` field, four mutation fixtures. Drawing already uses the selected library roof type.
- Copy tool repeats from the same base until Escape. Mirror creates copies by default; Ctrl/Cmd mirrors in place. Radial array preview honours shift. `minted_targets` is pub(crate).
- `flipOpenings` (axis none = four orientations in turn, `hand`, `facing`). Space is bound by the gestures owner.
- `hideElements` h, `isolateElements` j, `showAllElements` shift+j, `viewStoreyUp`/`Down` pageup/pagedown. They write the addressed window's own config only. Plan and section show a "show everything again" toggle while something is hidden; the 3D toggle now runs `showAllElements`. Select all, select similar, duplicate, copy to storeys, flip and delete skip hidden elements.

## Refresh scope (paths to cover)

Framework copy, cut, paste; `armPaste` and the canvas/world pointer commands of the paste tool; `pasteInPlace`, `duplicateSelection`, `selectPlaced`, `selectSimilar`, `copyToStoreys`, `flipOpenings`, `isolateElements`, `hideElements`, `showAllElements`, `viewStoreyUp`, `viewStoreyDown`.

## Tests written, not run

- `E/📋️clipboard/🧫️fixtures/🔣️.json` with `🧪️tests/🔬️unit` (mounted in the gestures test crate): placements, clipboard text round trip, openings, target storeys, refusals, paste tool, flip cycle, hidden filtering.
- `E/🧵️gestures/👯️duplicate/🧪️tests`: repeat copy, mirror default.
- Utilities hotkey test accepts `mod+`.
- No mounted-app test of the new commands, no test of hide/isolate/storey-view config writes, and no third-party reference for clipboard geometry.

## Likely compile failures

- `E/📋️clipboard`: paths of `apply_diff_cold`, `os_store::one_item`, `DslValue`, and the `ColdMutation`/`Mutation` trait imports; field names of snapshot rows.
- `set-roof-type-of`: both `Cargo.lock` files were edited by hand.
- `E/📋️manifest`: the `fn` casts in the `copyToStoreys` and `flipOpenings` argument options.
- `E/🎮️commands/📋️clipboard-actions`, `👁️view-actions`: trait dispatch behind one generic `handle`.
- The guidance owner's NoConfig to BimConfig rename runs over the new files too.

## Known limits

- Framework copy/cut have no window, so they use the selection as is (hiding already drops hidden elements from it).
- A railing hosted on a stair that is not copied keeps its host id; copying it to another storey is not handled.
- The framework menu "Paste" pastes in place (no pointer position reaches the hook).

## Grouping: proposal, not built

Smallest schema: `groups: id -> { name, members: [element id] }`. Flat (no nesting), an element is in at most one group, openings follow their host and are not members.

- Mutations `create-group`, `set-group` (name and/or members), `delete-group` (the grouping only, never the elements). `delete-elements` drops removed ids from members and removes a group left empty; the inverse restores both.
- Editor: mod+g group, mod+shift+g ungroup; a press on a member selects the group, a second press the member. Check both chords against the shell first.
- Copy/paste/copy to storeys: a group whose members are all copied is copied under new ids.
- IFC: `IfcGroup` with `IfcRelAssignsToGroup`, imported back the same way. Not `IfcElementAssembly`: it aggregates its parts and takes them out of storey containment, which changes spatial export and quantities.

Why not built: it needs a new collection in snapshot, diff, cascade, SQLite, codecs, IFC in/out and the outliner, which crosses other owners' areas.

## Second round (2026-12-22)

- Large copy and paste wrote nothing above `INVERSE_ROWS` restored rows: `E/📋️clipboard` now uses `cascade::closure(..).inverse(..)`, oversize is refused as `bim.clipboard.too-large`.
- Hosted railings: `modify::duplicate` re-hosts a copied railing on the copy of its stair, ramp or slab (this also affects copy, mirror and array). A hosted railing moved to another storey without its host is refused (`bim.clipboard.host-left`), because a hosted railing has no authored path.
- Schedule cells: name, number, usage, type, width, height and property columns of item rows are inputs that emit `setField` / `setProperty`; all other cells are text. A type cell accepts the type name or id. An edit on a selected row also applies to the other selected elements of the same kind.
- From gestures: `toggleSnap` got its args-bridge arm, labels, kind picker and `every_command` row (the arm and labels were missing); my 12 earlier commands were also missing from `every_command`. Backspace removes the last corner in the area tools. Hidden beams, slabs and spaces are no longer picked by reshape and ceiling-from-space. Walls hidden in a window still bound rooms for slab-from-walls.
- Open: snap ribbon toggles (guidance owns the group; needs the switched-off kinds in `BimConfig`), argument pickers (waiting for guidance's list functions), grouping (after the first full compile).
- Unverified: nothing compiled or run; only the fixtures were parsed. New tests: clipboard hosted railings, area backspace, schedule editable cells.
- Likely compile spots: `E/🎭️modes/✏️edit/🪟️windows/🧮️schedule` (`cell_action`, new `snapshot` argument of `table_parts`), `widened` and `named_type` in `set-field`, `record` helper in the clipboard test, snap option casts in `E/📋️manifest`.

## Modify operations (checked in the code, 2026-12-22)

All run in plan and 3D (plan coordinates), none in the section. Every operation is one history row.

| Operation | Element kinds | Typed input | Shortcut | State |
| --- | --- | --- | --- | --- |
| Trim / extend to a boundary | walls, boundary a wall | no | x / shift+x | existed; beams, slab edges or grids as boundary would need a schema change |
| Trim / extend to a corner | walls | no | shift+q | new (`corner`) |
| Align | every placed element | no | z | existed |
| Offset copy | walls; straight beams, curtain walls, grid lines | distance (new) | f | beams, curtain walls, grids new (via `copy-elements`) |
| Join / unjoin | walls | no | shift+o / alt+o | new commands; before only the `start_join` / `end_join` fields |
| Attach wall top to roof, slab, ceiling | walls (column tops through the `top` field) | target id | shift+r | existed |
| Attach wall base to slab, detach top and base | walls | target id | - | new (`attachWallBases`, `detachWalls`) |
| Match type and properties | same kind: type, properties, classifications | no | shift+p | new (`match`) |
| Rotate | every placed element | angle (existed) | q | existed |
| Linear / radial array | every placed element | copy count (new) | y / shift+y | typed count new |

New code: `E/🧵️gestures/{📐️corner,🖌️match}`, `E/🎮️commands/🤝️wall-joins`, each with a fixture and test; `set_element_property` added to `mutations::leaves`. Not compiled or run. `corner` and `match` stay idle until gestures adds their two `build_tool` lines.

## Argument pickers, BCF import, view opening (2026-12-22)

Argument pickers. Every argument that names a document entity is declared as `ArgSchema::Reference` with entity kinds (`element`, `type`, `any` and `classification-code` are the list names beyond the kinds). The React field asks the open document through the `semio.argument-options` query (`E/📋️manifest/🗂️picks`, `BimModelApp::document_query`), lists names, offers a search from nine rows, preselects the live selection and stays a plain selection field when the query is not answered. Export format is a static choice. No Rust under `🧰️framework` changed.

Framework TS changed: `📝️staged-args/🟦️.tsx`, new `📝️staged-args/🗂️picks/` (logic, fixture, test), `🏛️ShellHost/🟦️.tsx` (context provider), `📚️I18n` and `🌐️i18n/🤝️collaboration` (`referenceList.search`, `.choose`, en and de).

BCF import: command `importIssues` (`E/🎮️commands/📥️import-issues`), one history row, notice with issues, viewpoints and skipped. It adds `create_issue_comment` to the mutation `leaves` re-export.

`setView` `view`: a plan or section view chosen in a window that cannot show it opens the window that can. Camera views behave as before.

Review fix: `clipboard::visible` no longer lets hidden openings, or openings of hidden walls, through.

Tests run: `📝️staged-args/🗂️picks/🧪️tests` (bun) 3 pass. `ShellHost` and `staged-args` sources parse. `🧪️staged-arg-controls` (bun) does not start: `🖌️Paint2dHost` imports a missing `./🖼️images/🟦️.ts`, not touched here. No Rust compiled or run; no TS typecheck.

Limits: BCF files above 45 000 bytes are refused by the host, because the bounded command input is 64 KiB (BCF files with snapshots are often larger). The pickers query the mounted plugin instance only, not a browser-actor document or a spawned app. The wgpu shell has no picker.

Likely compile spots: `📋️manifest` closures `reference`/`one`/`ids_of`; `📋️manifest/🗂️picks` `(row.label)(labels).as_str()`; `📥️import-issues` collections `known`/`said`; new dev-dependency `bim-model-authored` with two hand-edited `Cargo.lock` files; the four new tests in `⌨️completeness` and `📋️clipboard`.

## Hidden elements and selection (review finding)

Rule: a command that edits the model, addressed at a plan, section or 3D window, acts only on what is selected and shown in that window. A command without a window (outliner, schedule, properties panel) acts on what is selected there, because it is visible in that list.

- One shared entry `dispatch_on_shown` (editor root) runs every command from both dispatch paths. For commands publishing on the Artifact lane it first moves hidden selected elements and openings out of `ctx.selected` (`conceal_hidden_selection`, gestures).
- When only hidden elements were selected and the command would do nothing or fail, it refuses with `bim.selection.hidden` (EN/DE).
- Ids a form pre-filled from the selection go through `ctx.named`. A command that takes `ids` must use it.
- Table test `no_edit_of_a_window_reaches_a_selected_element_it_hides` runs every Artifact command with hidden elements selected.
- Not compiled. The table test only proves something for commands that can run without other arguments.

## Pick lists for server-hosted documents and spawned apps

- Each window's action pane now gets its own list source: the mounted instance, or the verified actor for a server-hosted document. No framework Rust was needed.
- Answers are paged (2048 bytes per page, the actor's limit). Where no list loads, the field shows a search field and a notice, never a raw ID.
- Run: pick-list TypeScript test 4 of 4; changed TS files parse. The mode-windows test did not run (no DOM under `bun test`; the repo suite runner hit host memory limits). No typecheck.
- Not covered: the command palette and dialogs still use the focused document only. Whether a server-hosted actor really answers this capability is untested end to end.
