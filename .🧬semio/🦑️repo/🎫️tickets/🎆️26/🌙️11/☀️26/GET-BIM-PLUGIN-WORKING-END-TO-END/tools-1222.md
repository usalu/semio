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
- Ids a form pre-filled from the selection go through `ctx.named`. A command that takes `ids` must use it. A list that names only hidden elements is refused; only an empty list means "the selection" (reviewer finding).
- Table test `no_edit_of_a_window_reaches_a_selected_element_it_hides` runs every Artifact command with hidden elements selected.
- Not compiled. The table test only proves something for commands that can run without other arguments.

## Pick lists for server-hosted documents and spawned apps

- Each window's action pane now gets its own list source: the mounted instance, or the verified actor for a server-hosted document. No framework Rust was needed.
- Answers are paged (2048 bytes per page, the actor's limit). Where no list loads, the field shows a search field and a notice, never a raw ID.
- Run: pick-list TypeScript test 4 of 4; changed TS files parse. The mode-windows test did not run (no DOM under `bun test`; the repo suite runner hit host memory limits). No typecheck.
- Not covered: the command palette and dialogs still use the focused document only. Whether a server-hosted actor really answers this capability is untested end to end.

## BCF import over the file route

- The 45,000-byte path is gone: no `payload` argument, no base64, no old refusal text. `importIssues` only opens the file choice (host-only lane, refresh class `download`) and declares `fileAccept`, `fileMediaType`, `fileMaximumBytes` (64 MiB) as hidden argument defaults.
- `FILE_ACTIONS` and `file_action_stream` are in `E/🖥️play-app` (BimModelApp), a match by action. The reader is `IssueStream` in `E/🎮️commands/📥️import-issues`.
- `BcfCursor` (`S/🚪️io/💬️bcf`) reads version and folders, then 16 topics a step; `read_document` uses it. Snapshot images are not inflated. Each step re-reads the zip directory.
- Refusals EN/DE: unreadable, no issues, no element of this model (only when the file selects components and none resolves), nothing new, over 64 MB.
- TypeScript (`document-load-effects`): where the file route is not available (server-hosted document), the pick now ends in "import failed" and no longer dispatches the action.
- Fixtures are written by CPython `zipfile`/ElementTree (`generate-bcf-fixtures-1222.py`); `large.bcf` is 1.1 MB. Test `a_bcf_file_over_a_megabyte_is_taken_over_in_bounded_steps`. Not compiled or run. TS: host-effects file parses.
- Lost with the new route, needs framework Rust: the refusal text reaches the guest fault but not the person (no `fault` in the acknowledgment), the "N imported, K skipped" notice (a file action returns only mutations), and import on server-hosted documents.


## Grouping, built as a patch (grouping-1222.patch, not live)

Apply from the repository root with `git apply` and the patch path. `git apply --check` passed on 2026-12-22. The patch is regenerated from live files by `gen.py` in the session scratchpad.

Built: `groups` record in the model (JSON, TS, proto, GraphQL, SQLite), mutations `create-group` (tag 25009), `set-group` (25010), `delete-group` (25011), cascade on delete with undo, split keeps membership, copies of a whole group (duplicate, paste, copy to storeys, array, mirror copy, copy drag) make a new group, entity row with outliner section "Groups", select tool (click selects the group, double click enters, Escape leaves, marquee takes whole groups), creating inside an entered group joins it, commands `groupSelection` (mod+g), `ungroupSelection` (mod+shift+g), `removeFromGroup`, `enterGroup`, `leaveGroup` with EN/DE texts, refusals, ribbon category and refresh-scope rows, IFC export and import as IfcGroup `SemioGroup` (IFC2x3 and IFC4; the importer also takes untyped IfcGroup).

Differences from the design (grouping-1222.md):
- No "Group" schedule column. It needs a new `ScheduleField` value across the schedule schema, SQLite and inference.
- A pick in the 3D window of an element that is not yet selected selects only that element, because the host selects it without the gesture.
- Selecting a group row in the outliner selects the group record, not its members.

New crate `semio-s-artifact-bim-model-mut-any-192` (folder `🧬️mutations/👪️create-group/📦️packages/🦀️rust`). Its `[[package]]` entries are in the patch for the model, bridge and hub `Cargo.lock`; the workspace member is in the model `Cargo.toml`.

Checks run on the patched copy: ajv against the three schemas and the membership rules on the 13 mutation fixtures (1 pass, 146 expects), SQLite TS tests (13 and 4 pass), TS parse of the changed TS files (0 errors). JSON files parse. No Rust compiled or run, no TS typecheck.

Not covered by a third party: the IFC group round trip (ifcopenshell is not installed here) and the select-tool pick table.

Compile spots most likely to fail: the new leaf crate, `cascade` additions, `Step.enter` / `ToolContext.entered`, the `🎮️commands/👪️groups` imports, `🧩️entities/👪️groups` (`field!` with a custom writer), IFC `👪️groups` import types, the hand-edited lock files.

Files (S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`; fixture files under `🧫️fixtures` omitted):
- `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`
- `S/✏️editor/🎮️commands/👪️groups/🦀️.rs`
- `S/✏️editor/🎮️commands/🪜️move-storey/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`
- `S/✏️editor/📋️manifest/🦀️.rs`
- `S/✏️editor/📌️panels/🌳️outliner/🦀️.rs`
- `S/✏️editor/📢️fault-notices/🦀️.rs`
- `S/✏️editor/🔀️args-bridge/🦀️.rs`
- `S/✏️editor/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs`
- `S/✏️editor/🗣️terminology/🎮️command-and-argument-labels/🦀️.rs`
- `S/✏️editor/🗣️terminology/🏠️model-and-window-labels/🦀️.rs`
- `S/✏️editor/🦀️.rs`
- `S/✏️editor/🧩️entities/👪️groups/🦀️.rs`
- `S/✏️editor/🧩️entities/🔎️project-and-lookup/🦀️.rs`
- `S/✏️editor/🧩️entities/🗂️entity-table/🦀️.rs`
- `S/✏️editor/🧩️entities/🦀️.rs`
- `S/✏️editor/🧩️entities/🧪️tests/🔬️unit/🦀️.rs`
- `S/✏️editor/🧪️tests/🎯️refresh-scope/🗂️fixtures/🔣️.json`
- `S/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `S/✏️editor/🧪️tests/🧰️fixture/🦀️.rs`
- `S/✏️editor/🧵️gestures/🎯️select/🦀️.rs`
- `S/✏️editor/🧵️gestures/🎯️select/🧪️tests/👪️groups/🔣️.json`
- `S/✏️editor/🧵️gestures/🎯️select/🧪️tests/🔬️unit/🦀️.rs`
- `S/✏️editor/🧵️gestures/🦀️.rs`
- `S/✏️editor/🧵️gestures/🧭️session/🦀️.rs`
- `S/✏️editor/🫧️transient/🦀️.rs`
- `S/✏️editor/🫧️transient/🧪️tests/🔬️unit/🦀️.rs`
- `S/✏️editor/🫧️transient/🧬️schema/🔗️.graphql`
- `S/✏️editor/🫧️transient/🧬️schema/🔣️.json`
- `S/✏️editor/🫧️transient/🧬️schema/🛰️.proto`
- `S/✏️editor/🫧️transient/🧬️schema/🟦️.ts`
- `S/🔮️oracles/🔣️.json`
- `S/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio`
- `S/🚪️io/📝️text/🧬️mutations/🗣️mutations.grammar.semio`
- `S/🚪️io/📤️export/🏗️ifc/👪️groups/🦀️.rs`
- `S/🚪️io/📤️export/🏗️ifc/🦀️.rs`
- `S/🚪️io/📥️import/🏗️ifc/👪️groups/🦀️.rs`
- `S/🚪️io/📥️import/🏗️ifc/🦀️.rs`
- `S/🚪️io/📥️import/🏗️ifc/🧪️tests/🔬️unit/🦀️.rs`
- `S/🚪️io/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🗄️schema/🟦️.ts`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧩️complete/🟦️.ts`
- `S/🧪️tests/🏙️mutate-model-1-any/🥒️.feature`
- `S/🧪️tests/🏙️mutate-model-1-any/🦀️.rs`
- `S/🧪️tests/👪️groups/🟦️.ts`
- `S/🧬️schema/💡️inferences/🕸️model-graph/🦀️.rs`
- `S/🧬️schema/📸️snapshot/🔗️.graphql`
- `S/🧬️schema/📸️snapshot/🔣️.json`
- `S/🧬️schema/📸️snapshot/🛰️.proto`
- `S/🧬️schema/📸️snapshot/🟦️.ts`
- `S/🧬️schema/📸️snapshot/🦀️.rs`
- `S/🧬️schema/📸️snapshot/🧱️entities/🦀️.rs`
- `S/🧬️schema/🔗️.graphql`
- `S/🧬️schema/🔣️.json`
- `S/🧬️schema/🔺️diff/🔗️.graphql`
- `S/🧬️schema/🔺️diff/🔣️.json`
- `S/🧬️schema/🔺️diff/🛰️.proto`
- `S/🧬️schema/🔺️diff/🟦️.ts`
- `S/🧬️schema/🔺️diff/🦀️.rs`
- `S/🧬️schema/🔺️diff/🩹️patches/🖋️hand-written/🦀️.rs`
- `S/🧬️schema/🛰️.proto`
- `S/🧬️schema/🟦️.ts`
- `S/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml`
- `S/🧬️schema/🧬️mutations/🌊️cascade/🦀️.rs`
- `S/🧬️schema/🧬️mutations/🌐️spatial-structure/🟦️.ts`
- `S/🧬️schema/🧬️mutations/🍰️split-slab/🔺️diff/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️create-group/↩️inverse/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️create-group/📦️packages/🦀️rust/Cargo.toml`
- `S/🧬️schema/🧬️mutations/👪️create-group/📦️packages/🦀️rust/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️create-group/🔣️.json`
- `S/🧬️schema/🧬️mutations/👪️create-group/🔺️diff/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️create-group/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️create-group/🦠️mutation/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️create-group/🧬️schema/🔣️.json`
- `S/🧬️schema/🧬️mutations/👪️delete-group/↩️inverse/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️delete-group/🔣️.json`
- `S/🧬️schema/🧬️mutations/👪️delete-group/🔺️diff/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️delete-group/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️delete-group/🦠️mutation/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️delete-group/🧬️schema/🔣️.json`
- `S/🧬️schema/🧬️mutations/👪️set-group/↩️inverse/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️set-group/🔣️.json`
- `S/🧬️schema/🧬️mutations/👪️set-group/🔺️diff/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️set-group/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️set-group/🦠️mutation/🦀️.rs`
- `S/🧬️schema/🧬️mutations/👪️set-group/🧬️schema/🔣️.json`
- `S/🧬️schema/🧬️mutations/🔗️.graphql`
- `S/🧬️schema/🧬️mutations/🔙️cascade-restore/🦀️.rs`
- `S/🧬️schema/🧬️mutations/🔣️.json`
- `S/🧬️schema/🧬️mutations/🛰️.proto`
- `S/🧬️schema/🧬️mutations/🟦️.ts`
- `S/🧬️schema/🧬️mutations/🥖️split-beam/🔺️diff/🦀️.rs`
- `S/🧬️schema/🧬️mutations/🦀️.rs`
- `S/🧬️schema/🧬️mutations/🦈️split-wall/🔺️diff/🦀️.rs`
- `S/🧬️schema/🧬️mutations/🧙️modify/👯️copies/🦀️.rs`
- `S/🧬️schema/🧬️mutations/🧵️elements/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/📦️packages/🦀️rust/📜️script.ts`
- `🌎️hub/Cargo.lock`

## importIssues on the new file-action notices (live)

- Success: notice `bim.bcf.imported` with `imported` (issues created) and `skipped` (issues of the file already in the model), through `take_notice()`. Refusals are codes `bim.bcf.unreadable | no-issues | no-elements | nothing-new | too-large`; EN/DE words are in the fault-notice table. The effect passes no `language` argument any more. Server-hosted documents run the same stream.
- A file that only adds comments reports 0 issues imported and every issue skipped.
- Files: `✏️editor/🎮️commands/📥️import-issues/🦀️.rs`, `🖥️play-app`, `📢️fault-notices`, `🗣️terminology/⚠️fault-and-utility-labels`, `🧪️tests/⌨️completeness` (`a_bcf_file_over_a_megabyte_is_taken_over_in_bounded_steps`). Not compiled or run.

## Grouping patch, three improvements (in grouping-1222.patch)

- One rule, `dispatch_context::grouped`: a group record stands for its members, a member for its whole group, except inside the entered group. Used for the plan, 3D, section, sheet and schedule bodies, the selection count, every command, copy and cut. A 3D click on a member therefore shows and acts on the whole group.
- A group row in the outliner is now a node of the `elements` domain (it was not) and means its members in the windows and commands. Panels keep the raw selection, so the group's name stays editable in properties. The outliner highlights the group row, not the member rows. `removeFromGroup` reads the raw selection, so one member can be taken out.
- Known difference: with one member picked in 3D, the windows highlight the group while the properties panel shows the picked member.
- Table: `🧵️gestures/🎯️select/🧪️tests/👪️groups/🔣️.json` `reads`; test `a_selection_is_read_through_its_groups_as_the_group_table_says`.
- IFC oracle: `🧪️tests/🧫️fixtures/🏗️ifc/👪️groups/` (IFC2x3 file written by IfcOpenShell 0.8.4.post1, table `🔣️.json`) and `🧪️tests/👪️groups/🐍️.py` (schema validation and membership; takes a file path as argument). Run on the patched copy with the installed reader: no validation problems, groups as expected. Rust test `the_group_file_an_outside_reader_checked_is_read_into_the_same_groups` reads the same file and table and round-trips. Not checked by IfcOpenShell: a file written by our exporter (needs a compiled build), and IFC4.
- Also fixed while building the fixture: a nested group with a lower instance id took its members before the holding group.
- `git apply --check` passes (179 files). Rust is not compiled. Likely spots: `grouped` closure lifetimes in `📮️dispatch-context`, the `render_with_request_context` edit in `🖥️play-app`, the two new unit tests.

## Cut, copy and delete act on exactly what is highlighted (in grouping-1222.patch)

- One resolution, `editor::bim::resolve_selection`: group expansion (`grouped`, literal inside the entered group), then `conceal_hidden_selection` for commands that change the model. `dispatch_on_shown` uses it for every command; copy and cut use it through `clipboard_selection` in `🖥️play-app`, which refuses with `bim.selection.hidden` when only hidden elements are left. `removeFromGroup` reads the raw selection.
- The clipboard hooks see no window transient, so the entered group is now a field of the app config (`BimConfig.enteredGroup`, schemas updated). The window transient field stays as the gesture's working copy and is overwritten from the config before each command; a change is published as a config replace. It therefore persists locally and holds for every window. The ten commands that can enter or leave a group gained the `Config` lane.
- `mod+g` on a selection that already is exactly one group does nothing, so the group keeps its name.
- Table: `🧪️tests/⌨️completeness/👪️acting/🔣️.json` (entered or not, all visible or one hidden, and refusals) with `copy_cut_and_delete_act_on_exactly_what_is_highlighted` for copy, cut and delete with undo.
- Not tested: the hooks' reading of the hidden list from the request's window configuration, and whether the clipboard request carries one. Without it, cut includes hidden members. Not compiled or run.

## Cut without a window (live, after the grouping patch went in)

- The clipboard hooks get one window's settings at most, and nothing names a focused or last active window. So each hide, isolate and show-all now also records the window's lists in `BimConfig.concealing` (those three commands gained the `Config` lane).
- A cut or `deleteSelection` that reaches no plan, section or 3D window is refused with `bim.selection.hidden-elsewhere` when it would remove a grouped element that some recorded window does not show. Copy is not refused.
- An entry of a window that was closed stays until the window is shown all again, so it can refuse a windowless cut after the window is gone.
- Test: `windowless` cases in `👪️acting/🔣️.json`, run through `dispatch_on_shown`; the clipboard hooks themselves are not driven. Not compiled or run.
- Likely compile spots: the `WindowConcealment` derives in `🎚️config`, `visibility` in `👁️view-actions` (now `&mut`), the `cut_fragment` override in `🖥️play-app`.

## Deferred "Group" schedule column: notes from commit-compute (af10abcbbfebbc915)

- Put the group name into `schedules::rows::Facts`, so the Schedule node's `AuthoredView` dependency sees a group edit (`groups` is already in model_graph READS).
- Keep it false in `rows::computed`, which is an exhaustive match, so the new `ScheduleField` needs an arm; `live::live` reads `Facts` from the snapshot and needs nothing else.

Closed windows (from a4bbe854b4342dc14's review): a command with a view now ignores records of windows that are not in `view.window_instances`, and the next hide, isolate or show-all drops them (`BimConfig::forgetting_closed`). This replaces the stale-entry limit above for every command that names its view. The clipboard hooks get no view, so a cut without a window can still be refused by a closed window's record until one of those three commands has run.

## Closed windows and windowless cut: what is possible (live)

- Delete with a view counts only open windows (`view.window_instances`).
- Clipboard cut counts every record. Missing framework hook: the clipboard hooks (`copy_fragment`, `cut_fragment`, `cut_operations`) receive no `ViewModel`, so no list of open windows, and apps get no window-closed or document-loaded hook. A `Fault` also carries no action, so the notice cannot offer a button.
- Instead the notice names the window (`{window}`) and says to run "Show All Elements". Run from any plan, section or 3D window, that command drops the records of closed windows, so a closed window's record is cleared in one step. A still open window has to be shown all in itself.
- Table: `windowless` asserts the named window. Not compiled or run; written before the BIM crates started compiling (none in `native-check-1222h1.log` at 09:07).

## A command skips everything its window does not show (patch `shown-selection-1222.patch`, version 2, not live)

Rule: delete, duplicate, cut, copy, move and the other changing commands, select all, select similar, click pick and box selection reach only what the addressed window shows. Another storey and the view crop count as not shown. Outliner and schedules act on the rows picked there.

One source of truth, decided per element, without linework or solids:
- `filters::view_admits` / `category_of_element`: view categories and phase. The plan and section drawings call it too.
- `visible_in_options`: design options and worksets, now read from the authored memberships (no inference). Every render calls it.
- Each window has `shows(snapshot, config)`: lists, options, then storey and crop (plan), building, depth and crop through `Frame::sees` (section), storeys, phase and section box through `meets_box` (3D). The 3D drawing calls the same `admits` and `meets_box`.
- `clipboard::sight(snapshot, ctx)` picks the rule of the window. Commands, clipboard hooks, select all/similar, the canvas pick and the gesture tools (`ToolContext::admits`) use it. Cost is per asked element plus a setup over views and storeys, so a pointer move with a selection does no drawing work.

Differences from the drawing, all from using authored data:
- Crop and section box use the authored extent: axes and outlines without thickness, columns and components as points. An element whose centre line is outside but whose face reaches in counts as not shown.
- A stair is taken to reach one run length around its start, so near a crop edge it can count as shown although it is not drawn.
- An opening has its host's extent; a void opening counts as shown in 3D.
- Section pick and box keep using the drawing (lists and options), so only commands apply the extent rule there.

Behaviour to be aware of:
- A shift-click in a window drops already selected elements that window does not show, as it did for hidden ones.
- Notification with the number of skipped elements (`selection_skipped`, EN and DE) when a changing command leaves some out; `bim.selection.hidden` when none is left.

Missing framework hooks (also copy and cut): clipboard hooks receive no instance owner and no view, so they cannot send the "number skipped" notification; there is no window-closed or document-loaded hook; a fault carries no action button.

Tests (completeness): `a_command_leaves_every_element_its_window_does_not_show` (table key `shown`, each reason in plan and 3D where the window has it), `a_box_and_select_all_reach_what_the_window_shows_and_a_thousand_are_decided_at_once` (100 ms bound for 1,000 ids on the demo), `what_a_view_draws_is_what_its_window_says_it_shows` (every drawn element of every demo view passes the rule; in plan views every wall the rule shows is drawn).

Checks run: `git apply --check` against the live tree, apply on a fresh copy equals the edited copy, fixture parses as JSON. No Rust compiled or run; the timing and the agreement test are unproven, and nothing was measured on the office model.

Likely compile spots: `Box<dyn Fn(&str) -> bool>` lifetimes in `sight` and `ToolContext::admits` in `settle_taken`; `impl Fn` opaque returns called with `&String`; the module paths of `stair_runs::run_of`, `modify::map::bounds`, `view_linework::frame::Frame`; `Default` of the window configs in the test.

## Bounded edits (T/bounded-edits-1222.patch, applied to the live tree 2026-12-22 15:43 by the coordinator)

What changed
- All ModelMutation variants are `sync_bounded` (none carries an imported asset).
- One function, `admitted` (gesture session), counts the largest operation (at most 258,048), the whole edit with 512 B envelopes (983,040) and the rows. Paste, duplicate, storey copy (through `place`), delete (through `plan`) and BCF import use it. The refusal `bim.edit.too-large` names both sizes in KB (EN and DE); BCF adds `bim.bcf.edit-too-large`.
- New mutation `copy-elements-to-storeys {ids, storeys, vector, prefix}` in the existing crate mut-any-179. No new crate, no Cargo.lock change. The re-basing moved into the modify kernel (`rebased`); its inverse is one `delete-elements` per target.
- Paste in the same document uses it too: `place` emits it whenever the model makes exactly the same records from the ids as from the clipping, else the create rows (other document, changed or cut sources).
- The group TypeScript test now counts only the group cases (13). Run on the patched copy: 1 pass.

Undo data does not travel
- `flush_outbound` sends `operation_envelopes`, built by `mutation_envelopes_from_edit_since`, whose `inverse` payload is empty (`📡️replication/🔗️causal/🦀️.rs` about line 864; history envelopes likewise). The decoder would count inverse bytes, but there are none, so deletions are judged forward only. Counting the inverse would refuse deliverable deletions. A table test deletes 2,500 walls: admitted, under 128 KiB sent, over 256 KiB kept for undo.
- Separate and unverified: the command's invocation result attaches the encoded inverse of the whole step to every mutation (`🔌️plugin/🧵️instance` emit dispatch). For many create rows that grows with the square of the count. Framework owner to judge.

Unverified: no Rust compiled or run; fixtures for the new mutation are generated, not replayed. Likely compile spots: imports in `📋️clipboard` and `🧭️session`, `refreshed!`/`edit!` in `👯️copies`, the long `sync_bounded(...)` list, the new clipboard tests (asset decode, crate paths).

## Edit result size (2026-12-22, after 15:43)

Question: `result_from_last_edit` copies the whole inverse of an edit into every forward mutation. Can a BIM command crash the plugin with it?

Finding (by reading): the copy is real, in `result_from_last_edit` and in `dispatch_emit_group`, and each copy appears in both `mutations` and `inverse_group`. No BIM command reaches the 8 MiB assert today:

- GUI commands, BCF import (natural file) and paste publish through typed operations, whose result carries no mutations.
- The only per-mutation builder for composed typed results runs when a caller asks for it, which only tests do.
- The plugin-exchange path checks the size and answers with a fault (`plugin.invocation-result-capacity`). The task-resume path encodes without a check; BIM spawns no tasks.
- Agent transaction commit (`commit_transaction_group`) does build the quadratic lists in guest memory and then drops them (only the edit id is returned). That is a memory cost, not the assert: 1,000 mutations with 40 KB of inverse is about 80 MB.

Rows at which the old builder would pass 8 MiB if a command did reach it (estimates from assumed sizes, not measured):

| Command | Shape | About |
| --- | --- | --- |
| BCF import | one forward per topic and comment | 440 rows |
| Paste from another document | one forward per element | 440 elements |
| Change, unjoin, renumber, if one mutation per element | one forward per element | 360 elements |
| Delete selection, cascade delete | one forward, large inverse | linear, about 18,000 elements |

Patch `edit-result-1222.patch` (not applied): the inverse of the edit is set on the first mutation only, the others carry an empty vector; the TypeScript check of the publication expects that. Children in a group already carried an empty inverse. Result size is then linear (about 12,000 forwards at an assumed 700 bytes each).

Files: the two Rust builders under `plugin/🧵️instance`, `browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts`, new `🧪️tests/edit-result.test.ts` and `🔣️edit-result.json`. Apply the Rust and TypeScript parts together.

Tests: `git apply --check` passes; `edit-result.test.ts` on a scratch copy 1 pass, 0 fail, covering 1,000 issues and 2,500 deleted elements as synthetic sizes. It proves the consumer only; no Rust producer test was written, and no Rust was compiled.

Seen, not changed: the same TypeScript check refuses an inverse vector with more than 4,096 operations.

## Editor command crate split (2026-12-22, live)

`…-move-storey` was over the build tool's crate limit. All command modules except `move_storey` now live in the new crate `semio-s-artifact-bim-model-commands` (`E/🎮️commands/📦️packages/🦀️rust`), which depends on move-storey. Users import the new paths; nothing is re-exported.

| Crate | Source bytes | Files |
| --- | --- | --- |
| move-storey | 190,592 | 13 |
| commands | 118,962 | 24 |

Also changed: five command sources (paths into move-storey), eight manifests, model workspace members, model and hub `Cargo.lock`, `📋️build-owners.json`, `🔒️dependencies.json`. `repo cargo … metadata --offline` passes; `hub-lock.py` reports no corrections. Sizes come from a script that follows the module mounts, not from the build tool. No Rust was compiled.

Near the limit: inferences 249,428, entities 247,325, editor (`…-bim`) 247,126 bytes. With the `testkit` feature the editor crate is 276,314 bytes (`E/🧪️tests/🧰️fixture`, 29,188), so a testkit build of it may be refused; not changed.

## Examples did not load (2026-12-23, live)

Cause: the three model texts predate the `groups` table. The text grammar requires every field that is not `Option`, even when the JSON schema lets it be absent.

| File | Missing |
| --- | --- |
| `🖼️assets/🎬️demo`, `🏡️house`, `🏢️office` `🗣️.dsl.semio` | `groups` only, at the top level and in no nested record |

`📸️snapshot.json` of all three validates against `S/🧬️schema/🔣️.json`; `groups` may be absent in JSON. No committed binary model fixture and no other BIM model text exists; the energy `.dsl.semio` fixtures are energy models.

New test `S/📚️examples/🧪️tests/📜️texts/🟦️.ts` (no Rust): reads every BIM model text into its schema shape, reports missing fields by path and validates texts and snapshots with Ajv. 7 pass, 0 fail; before the edit it failed on `.groups` for all three. The Rust counterpart already exists (`📚️examples/🧰️checks/🦀️.rs:64`, `parse_dsl` of each committed text).

### Invisible refusal (shell, by reading, not reproduced; not changed)

`R = framework/os renderer elements/🏛️ShellHost`.

- A notice is raised: `R/🔎️command-bar/🔶️scope/🟦️.tsx:65-68`, "Example … could not be opened: …".
- Every transient notice, errors included, is dismissed after 4 s (`R/🎚️shell-model/🟦️.tsx:65`, scheduled in `R/📬️artifact-opening/🟠️open-entries/🟦️.ts:68`). At boot the canvas is still a loading skeleton (`R/🖼️canvas-footer/🔸️canvas/🟦️.tsx:61`, `R/📋️panel-hosting/🔶️brand/🟦️.tsx:75`), so it can expire unseen.
- The reason shown is only the generic "The input could not be delivered." (`…command-bar/🔶️scope/🟦️.tsx:68` drops `outcome.diagnostic`).
- Suggested fix: keep `error` notices until closed, and pass `outcome.diagnostic?.message` as part of the reason. BIM cannot fix this: the fault is raised by the framework (`plugin/🧵️instance/🧷️command-routes/📥️staging/🧵️instance-root/🦀️.rs:27`).
