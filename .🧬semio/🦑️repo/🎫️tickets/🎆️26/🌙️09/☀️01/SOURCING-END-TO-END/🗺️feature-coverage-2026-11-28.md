# 🗺️ Sourcing Feature Coverage, 2026-11-28

Read-only audit of the 155 rows of `🗺️feature-inventory.md` against the four current journeys. The inventory's Journey column is stale and is replaced here. No product code or journey was edited.

## Method

- Each step body was read in `sourcing-journey.ts`, `journey-editing.ts`, `journey-history.ts`, `journey-surfaces.ts` and `journey-kit.ts`. A row is **Covered** only when a step triggers the feature through the UI or a command and asserts its effect.
- Step verdicts: every step in `🗑️generated/all-journeys/{journey,editing,history,surfaces}.txt` is PASS in en and de (summary exit 0 for all four). `history.txt` lists its 28 steps twice because two runs were appended; the audit uses one copy.
- Internal codec and plumbing tests were located by searching `✏️s/🔌️plugins/🪵️sourcing` for test names.

Coverage values: **Covered**, **Partial** (triggered, but part of the feature or its assertion is missing), **NO** (user-facing, no step), **NO (internal)** (not user-facing; test named where one exists).

Counts (155 rows): Covered 108, Partial 22, NO (user-facing) 8, NO (internal) 17.

## Step key

Journey files: `S` = `sourcing-journey.ts`, `E` = `journey-editing.ts`, `H` = `journey-history.ts`, `V` = `journey-surfaces.ts`. Each ID is the step title passed to the step helper, verbatim, in both en and de.

| ID | Journey file | Exact step title |
|---|---|---|
| S1 | sourcing-journey.ts | boot without program/descriptor faults or page errors |
| S2 | sourcing-journey.ts | Pool, Curated, Preview and Grid windows render |
| S3 | sourcing-journey.ts | Pool lists the ten demo stock kinds and the reuse rows |
| S4 | sourcing-journey.ts | Grid renders a 3D canvas |
| S5 | sourcing-journey.ts | curation add: Curated gains the row |
| S6 | sourcing-journey.ts | curation set count |
| S7 | sourcing-journey.ts | undo and redo of the count edit |
| S8 | sourcing-journey.ts | Preview renders the selected kind |
| S9 | sourcing-journey.ts | curation remove |
| S10 | sourcing-journey.ts | drag pool to curated and back |
| S11 | sourcing-journey.ts | filter by query |
| S12 | sourcing-journey.ts | filter by module |
| S13 | sourcing-journey.ts | filter by typology |
| S14 | sourcing-journey.ts | filter by minimum availability |
| S15 | sourcing-journey.ts | sort by availability |
| S16 | sourcing-journey.ts | example selector Demo to Empty to Demo |
| S17 | sourcing-journey.ts | folder save, reload and reconnect keep the curated state |
| E1 | journey-editing.ts | selection: a row click selects and paints the row, Escape clears |
| E2 | journey-editing.ts | selection: Set Selection Mode… Single and Multiple, Select All, Clear Selection |
| E3 | journey-editing.ts | selection: Select All shortcut and Escape with the table focused |
| E4 | journey-editing.ts | selection: Set Granularity… accepts object and refuses an unknown granularity |
| E5 | journey-editing.ts | selection: shift range, ctrl invert and alt subtract in the Pool |
| E6 | journey-editing.ts | selection: the Pool selection is painted in Curated and in the Preview |
| E7 | journey-editing.ts | selection: a Curated row click selects across Pool and Curated |
| E8 | journey-editing.ts | selection: Grid marquee selects the curated kinds, shift adds, ctrl subtracts, hover raises no fault |
| E9 | journey-editing.ts | clipboard: Copy, Cut and Paste move curated counts, every anchor pastes alike |
| E10 | journey-editing.ts | clipboard: copying an uncurated Pool row pastes one unit |
| E11 | journey-editing.ts | counts: typed entry in the Pool commits, zero removes, negative and invalid are refused, a large entry clamps |
| E12 | journey-editing.ts | counts: typed entry in Curated, Decrease and Increase buttons, bounds disable the buttons |
| E13 | journey-editing.ts | counts: the Curate row action adds one until the availability is reached |
| E14 | journey-editing.ts | row More menu: opens, Curate, Curate One Less and Remove act on the row |
| E15 | journey-editing.ts | Stock From Catalogue: restocks an emptied catalogue from the installed modules, keeps curated counts, via the action and the Restock button |
| E16 | journey-editing.ts | Curation Set Count…: value, delta, negative value and unknown object |
| E17 | journey-editing.ts | Set Active Example…: Demo reloads the catalogue and empties the curation |
| E18 | journey-editing.ts | Set Grid Instance Display…: all three options redraw the Grid canvas |
| E19 | journey-editing.ts | setContributions: the installed module packs show as module filters |
| E20 | journey-editing.ts | Note Shell Command and Record Tutorial are not user actions of the editor |
| H1 | journey-history.ts | history panel lists the actions and the recorded commands |
| H2 | journey-history.ts | undo and redo via the Actions menu |
| H3 | journey-history.ts | revert to command takes back only the newer commands |
| H4 | journey-history.ts | history command filter shows only mutations or only other commands |
| H5 | journey-history.ts | commit checkpoint keeps the curated state and records a checkpoint |
| H6 | journey-history.ts | checkout checkpoint returns the committed state |
| H7 | journey-history.ts | create alternative branches from the checkpoint and switch alternative moves between the lines |
| H8 | journey-history.ts | viewer role opens the same document and its history panel lists the commands |
| H9 | journey-history.ts | export document downloads a semio archive that carries the curated rows |
| H10 | journey-history.ts | import document restores the curated rows into the Empty example |
| H11 | journey-history.ts | a garbage file is refused as not a document archive and changes nothing |
| H12 | journey-history.ts | Save File writes the JSON rfc8259 natural file that an independent parser reads back to the curated rows |
| H13 | journey-history.ts | Open File re-imports the JSON natural file into the Empty example |
| H14 | journey-history.ts | text utf-8 and ZIP 2.0 ioEntries stay agent-only: the editor offers the archive pair and the JSON natural file |
| H15 | journey-history.ts | folder sync survives a short offline spell without freezing the editor |
| H16 | journey-history.ts | detach is offered once a folder is attached |
| H17 | journey-history.ts | detach stops saving to the folder and attaching the same folder again resumes it |
| H18 | journey-history.ts | a second browser context attached to the same folder keeps its own document and appends to the shared archive |
| H19 | journey-history.ts | history edit begin opens the editor for one mutation and shows the band |
| H20 | journey-history.ts | history edit input changes the draft value |
| H21 | journey-history.ts | history edit use selection takes the selected row as the reference |
| H22 | journey-history.ts | history edit withdraw removes a mutation from the replay and restore returns it |
| H23 | journey-history.ts | history edit accept replays the edit and discard drops a draft |
| H24 | journey-history.ts | history edit finalize opens the finish dialog with Overwrite and New alternative |
| H25 | journey-history.ts | history edit commit with Overwrite rewrites the history in place |
| H26 | journey-history.ts | history edit commit as New alternative keeps the original line |
| H27 | journey-history.ts | history edit back returns from the finish dialog to the review |
| H28 | journey-history.ts | history edit cancel replay, rerun and exit leave a consistent session |
| V1 | journey-surfaces.ts | boot without program/descriptor faults or page errors |
| V2 | journey-surfaces.ts | breadcrumb, role chip and role buttons name app, surface and locale |
| V3 | journey-surfaces.ts | every control of the editor surface has an accessible name |
| V4 | journey-surfaces.ts | window labels, column headers and surface names are in the active language |
| V5 | journey-surfaces.ts | pool sorts by Name, Module and Availability in both directions with aria-sort |
| V6 | journey-surfaces.ts | module toggles Beams, Windows, Slabs, Reuse and their combinations filter the pool |
| V7 | journey-surfaces.ts | module toggles carry the module names of the active language |
| V8 | journey-surfaces.ts | every typology option filters to its tree path and is labelled in the active language |
| V9 | journey-surfaces.ts | stock names, module column and typology column are localized rows |
| V10 | journey-surfaces.ts | curated sorts by Name, Availability and Count in both directions with aria-sort |
| V11 | journey-surfaces.ts | curate row action adds one more and remove clears the row |
| V12 | journey-surfaces.ts | empty example through the navbar selector and back to Demo |
| V13 | journey-surfaces.ts | empty example through Set Active Example and the registered examples |
| V14 | journey-surfaces.ts | preview shows the empty state, names its surface, follows a selection and clears on Escape |
| V15 | journey-surfaces.ts | grid draws reuse GLB meshes and instance display options change the scene |
| V16 | journey-surfaces.ts | grid pick and shift-drag rectangle selection select curated instances and Preview follows |
| V17 | journey-surfaces.ts | grid Select utility turns a plain drag into rectangle selection |
| V18 | journey-surfaces.ts | projection pane lists the camera projections and switching one keeps the grid alive |
| V19 | journey-surfaces.ts | window options pane names the instance display select with three options |
| V20 | journey-surfaces.ts | window Focus, Unfocus and Close work with the mouse on every window, keyboard Close works, palette and Display drag reopen |
| V21 | journey-surfaces.ts | utility bars are named and disabled when a window declares no utilities |
| V22 | journey-surfaces.ts | window Actions panes list the sourcing commands and Stock From Catalogue restocks |
| V23 | journey-surfaces.ts | command palette finds and runs sourcing commands |
| V24 | journey-surfaces.ts | dialogs and window events work from the keyboard |
| V25 | journey-surfaces.ts | layout survives desktop, tablet and mobile viewport widths without horizontal overflow |
| V26 | journey-surfaces.ts | split handle resizing changes the pool and curated widths |
| V27 | journey-surfaces.ts | switching Editor to Viewer and back by click keeps the document |
| V28 | journey-surfaces.ts | viewer table is read-only, localized and shows the curation |
| V29 | journey-surfaces.ts | viewer table sorts are not offered as edits and Escape keeps the document |
| V30 | journey-surfaces.ts | keyboard shortcuts switch Editor to Viewer and back |
| V31 | journey-surfaces.ts | four consecutive role round trips complete (each Editor retirement must succeed) |
| V32 | journey-surfaces.ts | role switches log no page errors, no intake rejections and no failed role switch |
| V33 | journey-surfaces.ts | settings language switch flips every sourcing label at runtime and back |
| V34 | journey-surfaces.ts | demo session example directory is not offered as an example |

## Coverage table

| # | Feature | Coverage | Notes |
|---|---|---|---|
| 1 | Editor app `#editor` opens for a catalogue document | Covered | V1, V2 (crumb and role chip assert the editor). S1 |
| 2 | Viewer app `#viewer` | Covered | V27, V28, H8 |
| 3 | Curation mode (implicit) | Partial | V2 matches the crumb "curation". No mode switch exists |
| 4 | Terminology breadcrumb and app breadcrumb | Partial | V2 asserts `semio · sourcing · curation`. "Designing with Existing Stock / Select" is not asserted |
| 5 | Default layout (Pool left, Curated over Preview, Grid right) | Partial | S2, V1 check window presence and order only. Positions are not asserted. Split resize is V26 |
| 6 | Viewer layout, single Table window | Covered | V27 asserts windows equal the table only, V28 |
| 7 | History panel in editor | Covered | H1 |
| 8 | History panel in viewer | Covered | H8 |
| 9 | Viewer View mode (eye icon) | Partial | V28, V29 assert the read-only table. Mode label and icon are not asserted |
| 10 | Pool window | Covered | S2, V4 |
| 11 | Curated window | Covered | S2, V4 |
| 12 | Preview window | Covered | S2, S8, V14 |
| 13 | Grid window | Covered | S2, S4 |
| 14 | Grid 3D canvas renders | Covered | S4, V15, E18 |
| 15 | Window actions shared by the four editor windows | Partial | E1 (interactionSelect), E2 (clearSelection, selectAll, setSelectionMode), E4 (granularity), H9 and H10 (export, import). cancelTypedOperation and hostEvent are not triggered. Hover only in E8 (no-fault check) |
| 16 | `loadDocumentJson` command | NO (internal) | Command channel only, no UI control. Test: load-document-json unit tests (`load_document_json_emits_a_load_document_effect_for_the_parsed_snapshot`) |
| 17 | `setActiveExample` command | Covered | E17, S16, V13, E15 (exampleId 0 and 1) |
| 18 | `stockFromCatalogue` command | Covered | E15 runs the action. V22 only lists it |
| 19 | `curationAdd` (Curate row action) | Covered | V11, E13 |
| 20 | `curationSetCount` | Covered | S6 (stepper), E11, E12, E16 |
| 21 | `curationRemove` | Covered | S9, V11, E14 |
| 22 | `dropOnPool` | Covered | S10 (curated row dragged to Pool) |
| 23 | `dropOnCurated` | Covered | S10 (Pool row dragged to Curated) |
| 24 | `setFilterQuery` | Covered | S11 |
| 25 | `setFilterModule` | Covered | S12 (Slabs), V6 (all four toggles and combinations) |
| 26 | `setFilterTypology` | Covered | S13 (option 1), V8 (all 18 options, tree paths asserted) |
| 27 | `setFilterMinAvailability` | Covered | S14 |
| 28 | `sortTable` | Covered | S15, V5, V10 |
| 29 | `setContributions` | NO (internal) | Host command. E19 asserts only the resulting module toggles, it does not dispatch the command. Tests: `dispatching_set_contributions_installs_the_module_into_the_live_catalogue`, `the_real_sourcing_module_pack_installs_through_the_live_contributions_lane` |
| 30 | `setGridInstanceDisplay` | Covered | E18, V15, V19 |
| 31 | Pool Name column, sortable | Covered | V5 |
| 32 | Pool Module column, sortable | Covered | V5 |
| 33 | Pool Typology column | Covered | V8, V9 (cell text asserted per option) |
| 34 | Pool Availability column, sortable | Covered | S15, V5 |
| 35 | Pool Curated stepper | Covered | S5, S6, E11, E12 |
| 36 | Pool table drag source | Covered | S10 |
| 37 | Pool table drop target | Covered | S10 |
| 38 | Filter combination (query, modules, typology, min availability, sort together) | NO | No step combines filters. Each is tested alone (S11 to S15, V6, V8) |
| 39 | Restock From Catalogue button | Covered | E15 clicks `sourcing-pool-restock` |
| 40 | Module filter toggles | Covered | S12, V6 |
| 41 | Typology filter options | Covered | V8 |
| 42 | Curated Name column, sortable | Covered | V10 |
| 43 | Curated Availability column, sortable | Covered | V10 |
| 44 | Curated Count column, sortable stepper | Covered | V10, S6 |
| 45 | Curated row actions Curate and Remove | Covered | V11, E13, E14, S9 |
| 46 | Curated table drag source and drop target | Covered | S10 |
| 47 | Curated sort fallback to document order | Partial | V10 covers name, availability and count. Fallback for other columns is not asserted |
| 48 | Select rows (click) | Covered | E1, S8 |
| 49 | Select with rectangle method | Partial | Rectangle is reached only via the Grid marquee (E8, V16). Not offered for Pool rows |
| 50 | Select with lasso method | NO | Not reachable in the UI (E notes: world host offers rectangle only) |
| 51 | Merge modes additive, subtractive, invertive, range | Covered | E5 (Pool: shift range, ctrl invertive, alt subtractive). E8 (Grid: shift additive, ctrl subtractive) |
| 52 | Hover broadcast | Partial | E8 hovers a Pool cell and asserts no page error only. Hover effect not asserted |
| 53 | Preview renders selected kind | Covered | S8, V14 |
| 54 | Preview empty state "No selection" | Covered | V14, E1 |
| 55 | Preview surface name "Object preview" | Covered | V14 (aria-label asserted) |
| 56 | Clear Selection | Covered | E2 (action), E1 (Escape) |
| 57 | Select All | Covered | E2 (action), E3 (mod+a) |
| 58 | Set Selection Mode single or multiple | Covered | E2 |
| 59 | Set Granularity | Covered | E4 |
| 60 | Cancel Operation (`cancelTypedOperation`) | NO | No UI control (E notes) |
| 61 | Window events blur, captureLost, retiring | Partial | V31 triggers retiring through role switches. Blur and captureLost are not triggered |
| 62 | Grid instance display select | Covered | V19, V15 |
| 63 | Option "Line behind grid" | Covered | E18 (distinct canvas hash), V15 (clicked) |
| 64 | Option "Representative only" | Covered | E18 |
| 65 | Option "Representative and count" | Covered | E18, V15 (hash differs from representative) |
| 66 | Grid rectangle selection on canvas | Covered | E8, V16, V17 |
| 67 | Grid geometry meshes (box, slab, frame, unit box) | Partial | S4 checks canvas only. E18 and V15 check hash change, not per-kind geometry |
| 68 | Reuse GLB meshes in Grid | Covered | V15 (200 responses for left and right GLB, not HTML) |
| 69 | Undo | Covered | S7, H2 |
| 70 | Redo | Covered | S7, H2 |
| 71 | Commit Checkpoint | Covered | H5 |
| 72 | Create Alternative | Covered | H7 |
| 73 | Switch Alternative | Covered | H7 |
| 74 | Checkout Checkpoint | Covered | H6 |
| 75 | Revert to Command | Covered | H3 |
| 76 | Edit Mutation (begin) | Covered | H19 |
| 77 | Set Mutation Input | Covered | H20 (draft field value asserted) |
| 78 | Use Selection | Partial | H21 clicks the button, but its assertion matches "Steel IPE 200" already present in the pool body, so it passes without proof |
| 79 | Withdraw Mutation | Covered | H22 |
| 80 | Restore Mutation | Covered | H22 |
| 81 | Accept Draft | Covered | H23 (asserts finalize is visible. Replayed value is not asserted) |
| 82 | Discard Draft | Covered | H23 |
| 83 | Finalize History Edit | Covered | H24 |
| 84 | Commit History Edit (Overwrite) | Covered | H25 |
| 85 | Back to Review | Covered | H27 (Escape) |
| 86 | Exit History Editing | Covered | H28 |
| 87 | Cancel Replay | Partial | H28 clicks cancel-replay with `.catch(() => undefined)`. The step passes if the button is absent |
| 88 | Replay Again (rerun) | Partial | H28 clicks rerun only when enabled |
| 89 | Finish-history dialog (Overwrite, New alternative) | Covered | H24, H25, H26 |
| 90 | History command filter | Covered | H4 |
| 91 | Copy | Covered | E9 (window Actions menu) |
| 92 | Cut | Covered | E9 (window Actions menu) |
| 93 | Paste with anchors | Covered | E9 (all 7 anchors), E10 |
| 94 | Select All keybinding (mod+a) | Covered | E3 |
| 95 | Escape clears selection | Covered | E1, E3 |
| 96 | Note Shell Command | NO (internal) | Shell-only verb. E20 asserts absence from the palette. Test: `✏️editor/🧪️tests/🌉️actions/🦀️.rs` (`every_command_round_trips_through_text_and_binary`) |
| 97 | Record Tutorial | NO (internal) | Same as 96 |
| 98 | Export Document | Covered | H9 |
| 99 | Import Document | Covered | H10, H11 |
| 100 | Viewer Copy keybinding mod+c | NO | No step copies in the viewer |
| 101 | Viewer Table: cancel, hostEvent, export, import | Partial | V27 to V29 cover the table. No export, import or cancel in the viewer |
| 102 | Viewer history filter, note, tutorial, copy | NO | H8 lists viewer rows only. Filter, copy not triggered. Note and tutorial are shell-only |
| 103 | Viewer io (none declared) | NO (internal) | Declaration only. No viewer io step |
| 104 | Text utf-8 export | NO (internal) | Agent-only. H14 asserts it is absent from the editor menu. Tests: `curated_state_round_trips_through_text_utf8`, `io_fixture_text_utf8_round_trips_the_kit_and_every_sample` |
| 105 | Text utf-8 import | NO (internal) | Agent-only (H14). Same tests as 104 |
| 106 | JSON rfc8259 export | Covered | H12 (Save File). Inventory said Export Document, which is wrong |
| 107 | JSON rfc8259 import | Covered | H13 (Open File) |
| 108 | ZIP 2.0 export | NO (internal) | Agent-only (H14). Export Document writes a `.semio-archive` (magic SEM), not ZIP. Tests: `curated_state_round_trips_through_zip_2_0`, `io_fixture_zip_archive_members_match_and_restore_the_kit` |
| 109 | ZIP 2.0 import | NO (internal) | Agent-only (H14). Same tests as 108 |
| 110 | Load Document JSON | NO (internal) | Same as 16 |
| 111 | Catalog output port `catalog:out` | NO | Graph port for the downstream puzzle kit, not in a sourcing journey. H14 asserts only menu absence |
| 112 | Binary snapshot codec | NO (internal) | No dedicated test. Only wiring in `🚪️io/💾️binary/📸️snapshot/🦀️.rs` |
| 113 | SQLite snapshot codec | NO (internal) | Rust: `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` (`sqlite_snapshot_curation_*`). TS: `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` |
| 114 | Diff codecs (text, binary) | NO (internal) | Rust: `🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs` (`parent_diff_*`, `positional_curated_delta_*`). No test in the text or binary diff codec folders |
| 115 | Mutation codecs (text, binary) | NO (internal) | Rust: `🚪️io/📝️text/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (`op_text_round_trips_*`, `every_variant_op_text_round_trips`). `🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (`op_binary_round_trips_and_agrees_with_text`). H19 to H28 drive them indirectly |
| 116 | Demo example (12 kinds) | Covered | S3, V6 |
| 117 | Empty example | Covered | V12, V13, H10, E15. Inventory "NO" is stale |
| 118 | Demo session example directory | NO (internal) | Not registered. V34 asserts it is not offered |
| 119 | Beams module rows | Covered | S3, S14, V9 |
| 120 | Beams typology tree | Covered | V8 |
| 121 | Beams module toggle label | Covered | V6, V7 (German "Balken" asserted). Inventory "English only" is stale |
| 122 | Slabs module rows | Covered | S3, V9 |
| 123 | Slabs typology tree | Covered | V8 |
| 124 | Slabs module toggle | Covered | S12, V6 |
| 125 | Windows module rows | Covered | S3, V9 |
| 126 | Windows typology tree | Covered | V8 |
| 127 | Windows module toggle | Covered | V6 |
| 128 | Reuse stock rows | Covered | S3, V6, V9 |
| 129 | Contributions lane (2048-byte cap) | NO (internal) | Host-pushed. E19 checks effect only. Tests: `the_contributions_lane_is_priced_apart_from_the_filter_text_envelope`, `sourcing_contribution_envelope_rejects_depth_string_and_cardinality_plus_one_before_parse` |
| 130 | Restock adds all installed module kinds | Covered | E15 (ten module kinds back, curated counts kept) |
| 131 | Filter config keys | Covered | Effects in S11 to S15, V5 to V8. Config tests: `✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs` |
| 132 | Grid instance display config | Covered | E18, V15, V19 |
| 133 | Contributions config | NO (internal) | Host configuration. Tests: `sourcing_module_contributions_are_configuration_owned`, `default_contributions_json` |
| 134 | Folder sync (attach, save, reload, reconnect) | Covered | S17, H15 to H18 |
| 135 | Presence (multi-user) | NO | Not implemented (empty placeholders). H18 covers two contexts on one folder, not presence |
| 136 | Window labels en and de | Covered | S2, V4, V33 |
| 137 | Filter labels | Covered | S11, S13, S14, V8 |
| 138 | Column labels | Covered | V4, V9 |
| 139 | Row action labels Curate and Remove | Covered | E14, V11, S9 |
| 140 | Restock From Catalogue label | Partial | V23 finds the palette label. The pool filter-bar button is clicked by id. Its label is not asserted |
| 141 | "No selection" empty state | Covered | V14 |
| 142 | Instance display option labels | Covered | V19, V15 |
| 143 | Drag hint "Drag to window" | Partial | S10 drags. Hint text is stripped by `names()` and never asserted |
| 144 | Command labels and descriptions | Partial | V22 checks action ids. V23 finds two labels. Descriptions are not asserted |
| 145 | Table and surface accessible names | Partial | Object preview asserted (V14). Pool and Curated table names in V4, and the viewer tabpanel in V28, use `?? expected` fallbacks, so they pass with no aria-label |
| 146 | Module labels localized | Covered | V7, V9, V33. Inventory gap is closed |
| 147 | Example and stock names localized | Covered | V9, V33. Inventory gap is closed |
| 148 | Window panels exposed as tabpanels | Covered | S2 (tabpanel locators), V4 |
| 149 | Sortable headers with aria-sort | Covered | V5, V10 |
| 150 | Named filter controls | Covered | V3, S11 to S14 |
| 151 | Drag handle `data-drag-role="transfer"` with localized hint | Partial | S10 uses the handle. Localized hint not asserted |
| 152 | Editor keyboard shortcuts | Partial | Keyboard: mod+z, mod+shift+z (S7), mod+a and Escape (E1, E3). mod+c, mod+x, mod+v run only via menu actions (E9) |
| 153 | Viewer keyboard shortcut mod+c | NO | Not exercised |
| 154 | Window events end open gestures cleanly | Partial | V31 covers retiring. Blur and captureLost not triggered |
| 155 | Finish-history dialog keyboard flow | Partial | H27 uses Escape to return. Focus placement is not asserted |

## Corrections to the inventory

- Rows 117 and 121 are covered now (the inventory's NO and "English-only" are stale). Rows 146 and 147 are localized (their gap is closed by V7, V9, V33).
- Rows 106 and 107 are the Save File and Open File steps (H12, H13), not Export Document.
- Rows 104, 105, 108 and 109 are agent-only per H14. The editor's Export Document writes a `.semio-archive` with magic SEM, not ZIP 2.0. H14 asserts their absence, so they are not user-facing.
- Rows 96 and 97 are shell-only. E20 asserts their absence from the palette.
- Row 16 and row 110 (`loadDocumentJson`) have no UI trigger. They are NO (internal).
- The `surface-features.md` and `editing-features.md` status lines ("64 of 68 pass", "15/20") predate the current generated results, which are all PASS.

## Uncovered user-facing features (prioritized)

Scope: the 8 NO rows, then the Partial rows whose missing part is user-visible. Each entry gives the trigger from the inventory and a suggested step. Suggested steps assert effects, and each one must pass in en and de.

### A. No journey step at all (NO rows)

1. **Row 38, filter combination.** Trigger: set the query, a module toggle, a typology option, minimum availability and a column sort together in the Pool filter bar. Suggested step: `journey-surfaces.ts`, new step "filters combine: query, typology, minimum availability and sort", after V15. Use query "steel", typology option 5 (Beams > Steel), minimum availability 10. Assert the Pool lists only "Steel IPE 200" (en) or "Stahl IPE 200" (de). Then sort by Name ascending and assert the order. Clear all filters and assert 12 rows.
2. **Rows 100 and 153, viewer Copy mod+c.** Trigger: viewer role, select a row, press Ctrl/Cmd+C. Suggested step: `journey-surfaces.ts`, after V29, "viewer copy keeps the document". Grant clipboard permissions (as E does), select "KVH C24 100×200", press `ControlOrMeta+c`, read the clipboard, and assert it is non-empty and contains the row name. Assert the curated count and the undo state are unchanged. Confirm the viewer's copy result before asserting its text.
3. **Row 102, viewer history filter and viewer Copy.** Trigger: viewer role, History panel filter select, Actions menu Copy. Suggested step: `journey-history.ts`, extend H8. Curate one kind, switch to the viewer, choose the filter option "withoutMutations" and assert only non-mutation rows (same assertion as H4).
4. **Row 101, viewer export and import.** Trigger: viewer Actions menu, Export Document or Import Document. Suggested step: `journey-history.ts`, new step after H8 "viewer exports the same archive". Assert the download name matches `curation-…semio-archive` and the magic is SEM.
5. **Row 111, `catalog:out` port.** Trigger: connect the sourcing output port in the downstream puzzle graph. Not coverable by the sourcing journeys. Suggested: a journey in the graph app. Assert the connected kit lists the curated kinds with counts, en and de.
6. **Row 50 (lasso) and row 60 (Cancel Operation).** Not reachable in the UI today. Decide whether to expose them first. Once exposed, add a step to `journey-editing.ts` (lasso drag on the Grid) and a cancel step during a long export (cancel button, assert the operation stops and the document is unchanged).
7. **Row 135, presence.** Not implemented. No journey until it is.

### B. Partial rows, defects in existing steps (highest priority)

8. **Row 145, vacuous aria-label checks.** `journey-surfaces.ts` V4 (around line 158) and V28 (around line 515) fall back to the expected value when `aria-label` is null, so they pass without the name. Fix: assert the real `aria-label` of the Pool and Curated tables, and of the viewer tabpanel, equals the localized name (en "Pool table" / de "Pool-Tabelle", en "Curated table" / de "Kuratierte Tabelle", en "Table" / de "Tabelle").
9. **Row 78, Use Selection.** `journey-history.ts` H21 (around line 339) asserts the body contains "Steel IPE 200", which is always true. Fix: assert the history editor's reference field shows the selected mutation's row, not body text.
10. **Rows 87 and 88, Cancel Replay and Rerun.** `journey-history.ts` H28 (around lines 390 to 392) swallows the cancel click and only clicks rerun if enabled. Fix: make both clicks mandatory when the buttons are enabled, and assert the resulting state.
11. **Row 152, keyboard copy, cut and paste.** `journey-editing.ts` E9 runs Copy, Cut and Paste only through the Actions menu. Add the keyboard presses `ControlOrMeta+c`, `+x`, `+v` and assert the same counts.
12. **Row 47, sort fallback in Curated.** Add to V10: clicking the non-sortable Actions header changes no order and keeps document order (en and de).
13. **Rows 49, 52, 61, 154, 155, and hover and window events.** E8 hovers but asserts no fault only; assert the hovered row carries the hover state. V31 retires the editor; add blur (click outside a window) and captureLost assertions. In H27, assert that focus returns to the finalize control after Escape.
14. **Row 67, grid geometry kinds.** E18 and V15 check hash change only. Add a step that curates one box beam, one slab and one window kind and asserts a distinct canvas hash for each kind alone.
15. **Rows 140, 143, 144, 151, label coverage.** Assert the pool filter-bar button label ("Restock From Catalogue" / "Bestand aus Katalog") in V22, the drag hint text on the drag handle in S10, and the palette descriptions of stockFromCatalogue and setActiveExample in V23. Each in en and de.
16. **Rows 3, 4, 5, 9, layout, breadcrumb and mode.** In V1, assert bounding boxes: Pool left of Grid, Curated above Preview. In V2, assert the terminology breadcrumb text ("Designing with Existing Stock" / "Entwerfen mit Bestand", then "Select" / "Aussuchen"). In V27, assert the viewer's mode label ("View" / "Ansicht").
17. **Row 15, window actions cancelTypedOperation and hostEvent.** Depends on item 6. Once cancel is exposed, add the cancel path to E2. Assert hostEvent by closing a window and checking its open gesture ended.
