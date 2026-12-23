# 🧭 Report G: all-editors harness and component models (interim, paused by the coordinator)

## Live run (current harness; replaces the "Status", "Live run" and "Note run" text of the interim version)

`node ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/all-editors.mjs" --gateway .cache/native-mcp/t/debug/semio-os-mcp`

- Named kinds or plugins (`… --gateway <bin> s.note.note writer`) run afresh; `--failed` reruns every kind with a failed check; a full run resumes per check and starts a kind over that could not be created or opened; `--rerun` starts over. `--timeout <s>` per call (120), `--attempts <n>` for the mutating action (12), `--all-actions` adds the earlier sweep over every declared action, `--catalog <dir>`.
- Three lost calls in a row (timeout or dead server) stop a kind's remaining checks; other kinds go on.
- Results: `🗑️generated/G/live/<kind>.json` and `table.md` (per kind × check `pass`/`fail`/`n/a`, totals, every failure in full).
- Every answer is validated against its published output schema and every error must carry a code (check `typed`).

| tool | check | note |
|---|---|---|
| artifact_create, artifact_open | create, open, reopen | |
| artifact_snapshot | snapshot and every stamp comparison | |
| artifact_state | document-json, document-dsl, schema, config, windowConfigs, children, conflicts | DSL is n/a for kinds without one |
| view_get, view_apply | draft, windows, selection, camera | n/a when no selection or camera verb is published |
| ui_state, ui_command | ui-state, ui-command | |
| ui_focus, ui_reveal, ui_dialog_open | ui-surface | typed refusal accepted |
| context_resolve | context | |
| conversation_reply | conversation | typed refusal accepted |
| job_get, job_cancel | job (unknown handle), inference jobs | typed refusal accepted |
| capabilities_search, capabilities_describe | capabilities, action | history and clipboard actions are reported, not required |
| action_prepare, action_invoke | action | one safe mutation that changes the content stamp |
| action_cancel, transaction_begin/commit/rollback | action-cancel, transaction | need a successful action |
| history_undo, history_redo | undo-token | n/a when action_invoke returns no undo token |
| history_get | history-get, reopen | |
| history_apply | undo, redo, checkpoint, alternative, checkout, history-filter, revert, restore | |
| conflict_resolve | conflict-resolve | typed refusal accepted |
| inference_list/run/get | inferences | every declared inference; n/a without one |
| inference_submit/events/approve/cancel | inference-job | first declared inference; approve and cancel accept a typed refusal |
| artifact_export, artifact_validate | export, validate | default format and every other available port |

All 37 tools the 13:42 binary publishes are called by some check.

**Verified:** `node --check`; dry run over all 100 kinds, every call fits its input schema (the dry answers are invented). Live against `semio-os-mcp` of 13:42 for `s.note.note`: ui-state, ui-command, ui-surface, context, conversation, job and capabilities pass; `create` fails `PLUGIN_UNAVAILABLE`, cause `model-missing`, so **no document check has run live**.

**Seen live:** note's `copy`, `cut`, `paste`, `undo`, `redo`, the checkpoint/alternative and `historyEdit*` actions are not published as capabilities (history has `history_apply`; clipboard has no tool). `ui_state` lists `plugin.register` without a required argument, but `ui_command` refuses it for lacking `plugin`.

## Model builds
- Command: `node build-models.mjs` → `repo run-many --targets=component-model --projects=<47 packages> --configuration=prototype --parallel=1 --output=stream --language=en`.
- The launcher builds models with `<package>:component-model:prototype`, not `:component:prototype` as the roster says.
- A single `repo run …:component-model:prototype` spent about 25 minutes planning the project graph under memory contention and never reached compilation (blocker `g1-m14-387`).
- Disk: the published Note model generation is 148 MB and two generations are retained, so 47 new models need about 7 GB published (up to 14 GB with two generations each). Compile intermediates are unknown: no model build reached compilation. 21 GiB were free at the pause.
- The fleet tools offer no component build.

## Catalog declaration fixes (input `🗑️generated/shared/catalog-findings.txt`)

### Counts
Before is measured (the findings file, 3,491). There is no measured after count: the audit reads committed descriptors, and regenerating them needs plugin builds, which are paused. The table is a static attribution of each finding to where its answer now lives in the source; 0 findings are expected after regeneration, which nothing has verified yet.

| problem | before | source was already right (regeneration only) | source edited now |
|---|---|---|---|
| destructive flag missing | 309 | 183 | 126 |
| gesture route without audience | 5 | 0 | 5 |
| description missing | 3167 | 547 | 2620 |
| description cell not 24–480 | 5 | 4 (bim `armSupport`, `armLoad*`) | 1 (forms `updateForm`) |
| description shared within an app | 5 | 0 | 5 (png native paint) |

### Stale descriptors (do not edit by hand, regenerate)
- All stdio extensions: the six snapshot verbs (`snapshot_edit_commands`).
- gis terrain: `createElevationGrid`, `editOverlayShape`, `moveOverlayPosition`, both file imports, the clear and remove flags.
- bim: viewer `setActiveExample`, the four `armLoad*`/`armSupport` sentences.
- energy: `select-weather-file` and the seven air-loop mutation sentences.
Every other plugin in the findings needs both the source change below and regeneration.

### What changed
- Framework window kits (tree, document, table, text, image, mesh) and the stdio structural table kit describe their verbs; table row and column removal is destructive.
- energy: descriptions for all 306 native mutations in `✏️editor/🎮️commands/💬️descriptions/🦀️.rs` (a mutation without one now panics at manifest assembly); `remove-`, `replace-`, `clear-` and `delete-` mutations are destructive, as is `clear-weather-file`.
- norm: one `declare_item_edits` for the 15 editors; viewport and diagram verbs described; `norm.handle.*`, `norm.shortcut.*`, `norm.touch.*` are keyboard and touch routes and are declared `Input` audience (no longer offered to agents).
- PDF, XLSX, PNG, TIFF, AVI, WAV, semio mesh/brep, IFC, gis, draw, raster, procedural, trinity, wfc, playbook: descriptions on the declarations.
- Exports, removals and deletions that lacked the flag are destructive; `dropStep` and `dropOnLayerTree` are `Input` (agents have `moveStep`, `moveLayer`).
- lowpoly: the law and fixture that required `exportMesh` to be non-destructive contradicted the catalog rule for user-path writes (which already applied approval at catalog level); fixture, schema and test now require destructive and `whenDestructive`.
- Energy and PDF sentences were drafted by two Haiku agents from docstrings and handlers; only random samples were read.

### Read-only viewers
A scan of the committed descriptors (151 viewer apps) finds one agent-facing `mutation` verb in viewers: `set-worksheet-pin` in the three XLSX viewers. The source already declares it `View`, so it is stale descriptor data. No viewer publishes a document editing command.

### Verification
- Every file under `✏️s/🔌️plugins` and the window kits that changed during the edit run parses (`rustfmt`, no syntax errors). That is not a type check.
- **Type check not done.** One `cargo check --keep-going` over the 50 touched packages from the root workspace is queued behind other owners' builds in `native-cargo.sh`; it had not started after about three hours. Result goes to `🗑️generated/G/catalog-check.log` (last line `exit <code>`). If that process is gone, run `sh native-cargo.sh check --offline --keep-going --manifest-path Cargo.toml -p …` again for the packages of the edited files.
- No test was run, including the changed lowpoly law and the norm shell-hook tests.
- The catalog audit was not re-run (needs regenerated descriptors).
- blocker: the build queue serves one cargo command at a time, and long `cargo test` runs hold it for tens of minutes, so a type check waits for hours.


## Input-audience routes: what an agent keeps

Derived from the source by `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/input-routes.py` (kept in the ticket; run from the repository root).

**Why hiding removes nothing.** `view_apply` and the `view_get` verb list do not filter by audience: `view_get` lists every verb with its `audience`, and `view_apply {verbId, input}` compiles the catalogue with all audiences (`🌉️mcp/🎥️view/🦀️.rs`, `describe` and `view_apply`; neither the action dispatch nor the policy reads the audience). Every route below therefore stays callable under its own verb id exactly as before. The audience only takes it out of capability search and the tool-facing catalogue. This is read from the source; it is not yet proven by a live call (no plugin builds).

**What the routes did.** The last column names the semantic way to the same effect. Of the 54 norm routes, 13 are handled by the norm command bridge (`command_from_action`); the other 41 are answered with `norm.editor.unhandled-action`, so calling them never changed anything.

| route (54 norm) | runs as an app action | same effect for an agent |
|---|---|---|
| `norm.shortcut.cycle-region-forward-true` | no: `norm.editor.unhandled-action` | `view_apply` {window} |
| `norm.shortcut.cycle-region-forward-false` | no: `norm.editor.unhandled-action` | `view_apply` {window} |
| `norm.shortcut.undo` | no: `norm.editor.unhandled-action` | `history_undo` |
| `norm.shortcut.redo` | no: `norm.editor.unhandled-action` | `history_redo` |
| `norm.shortcut.copy` | yes | `copyEntities` with explicit collection and ids (or clip) |
| `norm.shortcut.paste` | yes | `pasteEntities` with explicit collection and ids (or clip) |
| `norm.shortcut.duplicate` | yes | `duplicateEntities` with explicit collection and ids (or clip) |
| `norm.shortcut.delete` | yes | `deleteEntities` with explicit collection and ids (or clip) |
| `norm.shortcut.select-all` | no: `norm.editor.unhandled-action` | `view_apply` framework verb `selectAll` |
| `norm.shortcut.search-catalogue` | no: `norm.editor.unhandled-action` | `capabilities_search` and the verb list of `view_get` |
| `norm.shortcut.next-check` | yes | `viewportAct` {action: "viewportStepCheck", number: 1} |
| `norm.shortcut.previous-check` | yes | `viewportAct` {action: "viewportStepCheck", number: -1} |
| `norm.shortcut.next-governing-check` | yes | `viewportAct` {action: "viewportStepGoverning", number: 1} |
| `norm.shortcut.previous-governing-check` | yes | `viewportAct` {action: "viewportStepGoverning", number: -1} |
| `norm.shortcut.toggle-scene-as-list` | no: `norm.editor.unhandled-action` | `artifact_snapshot` returns the entities as data |
| `norm.shortcut.help` | no: `norm.editor.unhandled-action` | `view_get` facet `verbs` |
| `norm.shortcut.cycle-selection-forward-true` | no: `norm.editor.unhandled-action` | `view_apply` framework verb `interactionSelect` with the wanted entity id |
| `norm.shortcut.cycle-selection-forward-false` | no: `norm.editor.unhandled-action` | `view_apply` framework verb `interactionSelect` with the wanted entity id |
| `norm.shortcut.enter-handles` | no: `norm.editor.unhandled-action` | keyboard focus only; the values are written with `setFields` / `setField` |
| `norm.shortcut.orbit-left` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.orbit-right` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.orbit-up` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.orbit-down` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.pan-left` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.pan-right` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.pan-up` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.pan-down` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.zoom-in` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.zoom-out` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.reset-view` | no: `norm.editor.unhandled-action` | none: the model-view camera is renderer state, and no norm verb moves it |
| `norm.shortcut.next-combination` | yes | `viewportAct` {action: "viewportStepCombination", number: 1} |
| `norm.shortcut.previous-combination` | yes | `viewportAct` {action: "viewportStepCombination", number: -1} |
| `norm.shortcut.clear-selection` | no: `norm.editor.unhandled-action` | `view_apply` framework verb `clearSelection` |
| `norm.handle.tab.forward` | no: `norm.editor.unhandled-action` | keyboard focus only |
| `norm.handle.tab.backward` | no: `norm.editor.unhandled-action` | keyboard focus only |
| `norm.handle.cycle-grip.forward` | no: `norm.editor.unhandled-action` | keyboard focus only |
| `norm.handle.cycle-grip.backward` | no: `norm.editor.unhandled-action` | keyboard focus only |
| `norm.handle.enter.normal` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the typed value |
| `norm.handle.escape.normal` | no: `norm.editor.unhandled-action` | nothing to cancel: an agent writes no open gesture |
| `norm.handle.arrow-left.fine` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-left.normal` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-left.large` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-right.fine` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-right.normal` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-right.large` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-up.fine` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-up.normal` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-up.large` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-down.fine` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-down.normal` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.handle.arrow-down.large` | no: `norm.editor.unhandled-action` | `setFields` / `setField` with the new value |
| `norm.touch.menu-open` | yes | `viewportAct` {action: "viewportTouchMenu", number: 1} |
| `norm.touch.menu-close` | yes | `viewportAct` {action: "viewportTouchMenu", number: 0} |
| `norm.touch.frame-selection` | yes | `viewportAct` {action: "viewportTouchFrame", number: 1} |

`Input` declarations added to plugin sources since the last commit:
- `dropOnLayerTree` in `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs`
Energy sources that declare an `Input` audience: 0

| other hidden route | same effect for an agent |
|---|---|
| `dropOnLayerTree` (draw) | `moveLayer` {layerId, targetId, dropPosition} or `dropLayerKind` {kind, targetId, dropPosition}; the handler only delegates to these two |

- `dropStep` (process, demonstrator) is **no longer hidden**: besides reordering (which `moveStep` covers) it re-parents a step onto a free piece (`change-step-input`), and no other command does that (`updateStep` emits only rename, enable, origin and measure). It is declared `Agent` again with a description that names both effects, and its `documentId` argument is labelled as the id of the open artifact. Not verified live: the handler ignores the call unless `documentId` equals the operation's parent document id.
- Energy declares no `Input` route. `worldSelect` (wfc) and `nodeGraphEdit` (procedural), which also sit in changed files, are not my declarations.
- The `viewportAct` description of the 15 norm editors now lists every `action` value and its argument, so the equivalents above are discoverable.

### Gaps closed (2026-12-22, afternoon)

The table and the three gaps above this line described the state before this change; the current behaviour is:

- **Camera and display.** `viewportSetCamera` {preset}, `viewportOrbit` {axis: yaw|pitch, degrees}, `viewportPan` {axis: horizontal|vertical, amount}, `viewportZoom` {factor}, `viewportResetView`, `viewportFrame` {target: all|selection|worst}, `viewportToggleLayer`, `viewportSetColourMap`, `viewportSetSection` {offset?}, `viewportSetDeformationScale`, `viewportSetLoadCase` {loadCase: caption or index} have handlers. They write new fields of the ephemeral view lane (schema twins `.graphql`, `.proto`, `.ts` updated), which the toolbar applies to the lowered scene. View audience, no document change, editor and viewer. An unknown layer or load case changes nothing and returns no error.
- **Own ids.** Every lane-backed window action runs under its own id and under `viewportAct`. `viewportStep` steps the selected track by one step; `viewportSeek` seeks. Arguments the view cannot take now fail with `norm.editor.action-args` instead of being ignored.
- **The routes without a handler.** Orbit, pan, zoom and reset shortcuts are implemented. No longer declared: undo, redo, select-all, clear-selection, cycle-region, cycle-selection, enter-handles, toggle-scene-as-list, search-catalogue, help, and all `norm.handle.*`. The key hook answers cycle-region and toggle-scene-as-list with `focusWindow`, clear-selection with `clearSelection`, Escape on a grip with `clearPreview`; arrows and Enter on a grip, cycle-selection, search and help are left to the shell.
- `diagramSelect` and `diagramToggleTable` are removed: the diagrams window always shows every diagram with its table.
- Viewers no longer declare copy, paste, duplicate and delete (`view_viewport_window_definition`).

**Keyboard gap that remains (accessibility).** Arrow nudges and Enter on a focused grip, cycle-selection, search and help never worked and now do nothing instead of failing; the shortcut map still lists them. Nudging needs a command that reads the current value from the document.

**`dropStep`.** The check could refuse an agent: it compared `documentId` with the store envelope id, which an agent cannot be relied on to know, and answered with a silent no-op. `documentId` is now optional (only a drag sends it; a different id is still refused). Fixture and `drop.json` updated; checked with Ajv and a JS oracle.

### Law: no declared action leads nowhere

- Runtime law `assert_every_declared_action_has_a_handler` (`semio_plugin::artifact_app_laws`): every window action and app or mode command must be answered by the bridge with something other than the refusal an undeclared id gets. Wired into all 30 norm editors and viewers (`mod declared_action_law` in each). **Not compiled or run.**
- Static check `declared-handlers.py` (ticket folder, all plugins): no violation found outside norm either. The eight remaining hits are row or node ids (4) and STEP keywords (4), read and confirmed by their helper names, not actions. It is a heuristic (a handler anywhere in the same artifact or the plugin's shared code counts), so it can miss a violation; only the runtime law, wired into the other plugins and run, would prove it. That wiring is open.

### Checks on this change

`rustc -Zparse-crate-root-only` over the 65 touched Rust files (syntax only), Ajv on the drop fixture, camera fixture generated with three.js. No type check and no test run: round 23's plugin log holds only `Terminated: 15`, and its framework part failed in `semio-renderer-wgpu-agent-elements` (`AgentRun: Clone`, not a file of this task).

## Sentence review (energy 306, PDF 85, English and German)

I read all of them against the command's fields and, for claims with numbers or refusals, the mutation docs or handler code.

- Energy: 39 German sentences rewritten. Three said the opposite of the truth (`delete-annual-schedule`, `delete-battery`, `delete-construction` read as "deletes while still in use"; the deletion is refused). One used the wrong term (`delete-zone`: HVAC object). 18 used "verweist ... neu", which is not German. The rest had the unit placed between noun and owner. `delete-infiltration` was wrong in both languages (claimed the zone has no leakage afterwards).
- PDF: German "Textzeile" for a text run and "Blatt" for page corrected; `set-outline` English now states that an empty title is refused; `set-info-field` English now names the PDF date format.
- Checked in code and correct: page rotation values, default font size 12, line width 1, 8x8 gray placeholder image, 8-unit pattern cell, 0.5 thresholds, page box removal with zero size.
- Not checked line by line in code: the longer PDF form, annotation and resource setters, and energy refusal lists that repeat the mutation's own doc comment.

## Verification after the route and sentence changes (2026-12-22 11:13)

- **Still no type check and no test run.** `cargo check --keep-going` over the 50 touched packages (pid 71329, output `🗑️generated/G/catalog-check.log`, last line `exit <code>`) waited the whole session behind other builds, among them priority ones that go ahead of it. None of the errors that check would find has been looked for or fixed.
- The `rustfmt` syntax check could not be repeated for the files changed since: no installed toolchain has `rustfmt` any more (blocker g1-m14-445). Those changes are string literals, one audience value and one argument label.
- To finish: read the log; if the process is gone, run `sh native-cargo.sh check --offline --keep-going --manifest-path Cargo.toml -p <packages of the edited files>`.

## Duplicate descriptions and central builds (2026-12-22 12:57)

- My sentence generation had put a second `.describe(...)` on definitions that already had one. Removed mine, the existing text wins: `set-node` (tree kit), `set-page` (document kit), `set-cell` (table kit), `setCamera` (gis map viewer); the coordinator had already corrected `textEdit` (text kit). A scan of every changed Rust file finds no further double on a definition of mine; it now reports none.
- Removing them made those four files equal to the last commit, so `keep-local-edits.py` put the old text back. I deleted their four entries in `🗑️generated/shared/local-edits` (each held only my own line) and removed the text again; it stayed.
- Builds are now run centrally by the coordinator. My package `🗑️generated/G/aggregate` (written by `aggregate-check.py`, since extended by D; D says: to regenerate it, pass `--editors` with the crate names, or the editor plugins D added drop out; previous manifest in `🗑️generated/D/aggregate-Cargo.toml.before`) is part of each round; result in `🗑️generated/shared/round-<n>-plugins.txt`. **No result exists yet (round 22 running), so none of my edits is type-checked.** My own earlier attempts: one failed on wrong package selection from the root workspace (`exit 101`, plugin crates are not members), one was terminated (`exit 143`).

## View targets and shortcut map (2026-12-22, evening)

- An unknown layer id or load case is now refused with `norm.view.unknown-layer` / `norm.view.unknown-load-case`, EN and DE, with the valid values. Editor (`viewport_act::handle`) and viewer (`norm_view_reduce`). Fixture `🎹️view-steps/🧪️tests/🧫️fixtures/🚫️unknown-view-targets.json`.
- Shortcut map: arrow nudge (from the stored value) and PageUp/PageDown cycle selection are implemented. Removed: Enter on a grip, Ctrl+K and `/`, `?`; the screen-reader grip text no longer promises Enter.
- Checks: Rust parse check of the changed app-surface files, TypeScript check and fixture replay of the grip-focus twin (18 steps). No Rust type check or test run (no Cargo builds allowed). Round 24 plugins and hub were terminated (exit 143) with no errors logged, so they prove nothing about these files.
- Fixed afterwards: `rest_parameter(handle, document)` returns the drag parameter that writes the current document value (zero for a grip relative to its start). `LaneOverlays.rests` / `resting(document)` carries it to the slider nodes and touch nudge rows (15 viewport windows); the arrow nudge uses the same function. TypeScript twin `restParameterV1`. Fixture `rests` (10 cases) in `🎯️grip-keyboard`; TypeScript replay 10/10 with node, Rust replay not run.

## Round 27 (plugins)

- `semio-s-plugin-norm-app-surface-panels` failed with 3 errors: private `viewport3d::scene` import in the viewport toolbar, and `Realisation::OutOfScope` not covered in `📚️catalogue-and-inspection`. Both fixed (parse check only).
- Everything depending on the panels crate was therefore not compiled; errors there can still surface in a later round.

## Declared-action law in every editor and viewer (2026-12-22)

`assert_every_declared_action_has_a_handler` is now one test per app: 145 editors and 151 viewers. None of it has been compiled or run (no Cargo builds); every changed `.rs` file passes `rustc -Zparse-crate-root-only`, and every crate that includes a changed file has the dev-dependencies (10 `Cargo.toml` edited). The factory and type paths are unchecked by a type checker.

What it can and cannot show:
- All viewers without their own `command_from_action` declare empty action and command lists (static reading), so their test passes trivially until they declare one.
- A static scan of the editors found no declared action without a handler. The scan is weak (literal ids only); only the runtime law decides.
- The law compares fault codes. A bridge that refuses bad staged arguments with the same code as an unknown id would be reported as unhandled.

Plugins under repair by D, C and F (pdf, block, process, forms, imperative, layout, lowpoly, playbook, fem, bim): the tests are in new files `🧪️tests/🚧️declared-action-law/🦀️.rs`, each mounted by a three-line `#[cfg(test)] mod` appended to an existing file.

Edits on this machine can silently fall back to the last commit: the changed files are in `.cache/f/unpublished-edits.jsonl` (watched by the running `keep-local-edits.py`) and in `kept-files.txt`.

### Round-27 crates I had edited before they were reassigned
- `norm-app-surface-panels`: `📚️catalogue-and-inspection/🦀️.rs` (`Realisation::OutOfScope` arms, EN and DE) and `🧊️viewport3d/🧰️toolbar/🦀️.rs` (`Vec3` import).
- `stdio-pdf-page-editor`: `🖼️page/🪟️windows/🦀️.rs` (`prepare_scene_pages` takes the scene by value).
- wfc bitmap editor, output window (same pattern, not on the round-27 list).
- Nothing edited in block, process or C's crates. None of these edits is verified by a build. Messages to D and C could not be delivered (no agent of that name is reachable).

### Editors
| App | Role | Test (under `✏️s/🔌️plugins/`, `🗿️artifacts`, `🏅️standards`, `🪆️subsets` left out) |
|---|---|---|
| WriterPlayApp | editor | `✒️writer/✒️writer/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| EquationPlayApp | editor | `➗️mathematical/➗️equation/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Wfc2dEditor | editor | `🀄️wfc/◻️2d/🔖️1/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs` |
| Grid2dEditor | editor | `🀄️wfc/🔲️grid2d/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| BitmapEditor | editor | `🀄️wfc/🖼️bitmap/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Wfc3dEditor | editor | `🀄️wfc/🧊️3d/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Grid3dEditor | editor | `🀄️wfc/🧱️grid3d/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Generation2dPlayApp | editor | `🌀️procedural/🌀️generation2d/🔖️1/✳️any/✏️editor/🧪️tests/🔬️app-fixture/🦀️.rs` |
| Generation3dPlayApp | editor | `🌀️procedural/🧊️generation3d/🧪️tests/🔬️app-fixture/🦀️.rs` |
| FlowPlayApp | editor | `🌊️flow/🌊️flow/🔖️1/✳️any/✏️editor/🎛️flow-play-app/🦀️.rs` |
| Gis3dPlayApp | editor | `🌍️gis/🏔️gisterrain/🔖️1/✳️any/✏️editor/🧪️tests/🧰️context/🦀️.rs` |
| Gis2dPlayApp | editor | `🌍️gis/🗺️gismap/🔖️1/✳️any/✏️editor/🧭️play-app-editor/🦀️.rs` |
| VcsPlayApp | editor | `🌿️vcs/🌿️vcs/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| AnimatePresentationPlayApp | editor | `🎞️animate/🎬️presentation/🔖️1/✳️any/✏️editor/🎛️play-app-editor/🦀️.rs` |
| ShootingPlayApp | editor | `🎥️shooting/🎥️shooting/🔖️1/✳️any/✏️editor/🕹️play-app/🦀️.rs` |
| PlaygroundEditor | editor | `🎪️demonstrator/🎪️playground/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SequencePlayApp | editor | `🎬️sequence/🎬️sequence/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Fem2dPlayApp | editor | `🏗️fem/◻️2d/🔖️1/🌐️any/✏️editor/🎛️play-app-editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Fem3dPlayApp | editor | `🏗️fem/🧊️3d/🔖️1/🌐️any/✏️editor/🖥️play-app/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| BimModelApp | editor | `🏙️bim/🏢️model/🔖️1/✳️any/✏️editor/🖥️play-app/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| ArchitectPlayApp | editor | `🏛️architect/🏛️program/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Process3dPlayApp | editor | `🏭️process/🧊️process3d/🔖️1/✳️any/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Process3dPlayApp | editor | `🏭️process/🧊️process3d/🔖️1/✳️any/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| LowpolyPlayApp | editor | `💠️lowpoly/💠️lowpoly/🔖️1/✳️any/✏️editor/🕹️play-app/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| ReasoningWiresPlayApp | editor | `💡️reasoning/🔌️wires/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| FormsPlayApp | editor | `📋️forms/📋️forms/🔖️1/✳️any/✏️editor/🕹️play-app/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| LayoutPlayApp | editor | `📏️layout/📏️layout/🔖️1/✳️any/✏️editor/🕹️layout-play-app/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| CadPlayApp | editor | `📐️cad/📐️cad/🔖️1/✳️any/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |
| En1990PlayApp | editor | `📕️norm/⚖️en1990/🔖️1/✳️any/✏️editor/🦀️.rs` |
| Din18599PlayApp | editor | `📕️norm/⚡️din18599/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1997PlayApp | editor | `📕️norm/🌍️en1997/🔖️1/✳️any/✏️editor/🦀️.rs` |
| Din16798PlayApp | editor | `📕️norm/🌬️din16798/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1991PlayApp | editor | `📕️norm/🏋️en1991/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1992PlayApp | editor | `📕️norm/🏛️en1992/🔖️1/✳️any/✏️editor/🦀️.rs` |
| Vdi3805PlayApp | editor | `📕️norm/🏭️vdi3805/🔖️1/✳️any/✏️editor/🦀️.rs` |
| Iso16757PlayApp | editor | `📕️norm/📇️iso16757/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1993PlayApp | editor | `📕️norm/🔩️en1993/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1994PlayApp | editor | `📕️norm/🧩️en1994/🔖️1/✳️any/✏️editor/🦀️.rs` |
| Din4108PlayApp | editor | `📕️norm/🧱️din4108/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1996PlayApp | editor | `📕️norm/🪨️en1996/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1995PlayApp | editor | `📕️norm/🪵️en1995/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1999PlayApp | editor | `📕️norm/🪶️en1999/🔖️1/✳️any/✏️editor/🦀️.rs` |
| En1998PlayApp | editor | `📕️norm/🫨️en1998/🔖️1/✳️any/✏️editor/🦀️.rs` |
| PlaybookPlayApp | editor | `📖️playbook/📖️playbook/🔖️1/✳️any/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| ModuleApp | app | `📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| ImperativePlayApp | editor | `📜️imperative/📜️procedure/🔖️1/✳️any/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| RemodelingPlayApp | editor | `📸️remodel/📸️remodeling/🔖️1/✳️any/✏️editor/🎛️artifact-editor/🦀️.rs` |
| EnergyModelEditor | editor | `🔋️energy/🔋️model/🔖️1/✳️any/✏️editor/🖥️editor-impl/🦀️.rs` |
| TrinityRewritingPlayApp | editor | `🔱️trinity/♻️rewriting/🔖️1/✳️any/✏️editor/🕹️play-app/🦀️.rs` |
| TrinityJackPlayApp | editor | `🔱️trinity/🔌️jack/🔖️1/✳️any/✏️editor/🕹️play-app/🦀️.rs` |
| DagPlayApp | editor | `🕸️dag/🕸️dag/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| DrawingPlayApp | editor | `🖍️draw/🖍️drawing/🔖️1/✳️any/✏️editor/🖥️play-app/🦀️.rs` |
| RasterPlayApp | editor | `🖨️raster/🖨️raster/🔖️1/✳️any/✏️editor/🖥️app/🦀️.rs` |
| LasAnyEditor | editor | `🗄️stdio/☁️las/🔖️1.0/🎩️header/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| HtmlEditor | editor | `🗄️stdio/🌐️html/🔖️5/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| EpwEditor | editor | `🗄️stdio/🌦️epw/🔖️energyplus/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| ZipAnyEditor | editor | `🗄️stdio/🎒️zip/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| ZipIso21320Editor | editor | `🗄️stdio/🎒️zip/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Gif87aEditor | editor | `🗄️stdio/🎞️gif/7️⃣87a/✳️any/✏️editor/🦀️.rs` |
| Gif89aEditor | editor | `🗄️stdio/🎞️gif/9️⃣89a/🧱️base/✏️editor/🦀️.rs` |
| Mp4Editor | editor | `🗄️stdio/🎥️mp4/🔖️isobmff/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SvgTinyEditor | editor | `🗄️stdio/🎨️svg/🔖️1.1/🔬️tiny/✏️editor/🦀️.rs` |
| SvgBasicEditor | editor | `🗄️stdio/🎨️svg/🔖️1.1/🔰️basic/✏️editor/🦀️.rs` |
| SvgAnyEditor | editor | `🗄️stdio/🎨️svg/🔖️1.1/🧱️base/✏️editor/🦀️.rs` |
| Mp3Editor | editor | `🗄️stdio/🎵️mp3/🔖️mpeg1-layer3/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc4AnyEditor | editor | `🗄️stdio/🏗️ifc/4️⃣4/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3CobieEditor | editor | `🗄️stdio/🏗️ifc/🔖️2x3/🏢️cobie/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3Cv20Editor | editor | `🗄️stdio/🏗️ifc/🔖️2x3/🤝️cv20/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3SavEditor | editor | `🗄️stdio/🏗️ifc/🔖️2x3/🧮️sav/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3AnyEditor | editor | `🗄️stdio/🏗️ifc/🔖️2x3/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc4x3AnyEditor | editor | `🗄️stdio/🏗️ifc/🔖️4x3/✳️any/✏️editor/🦀️.rs` |
| BcfAnyEditor | editor | `🗄️stdio/💬️bcf/🔖️2.1/🖊️markup/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| BinaryEditor | editor | `🗄️stdio/💾️binary/🔖️raw/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| CsvEditor | editor | `🗄️stdio/📊️csv/🔖️rfc4180/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc1Editor | editor | `🗄️stdio/📐️step/🔖️ap214/1️⃣cc1/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc2Editor | editor | `🗄️stdio/📐️step/🔖️ap214/2️⃣cc2/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc3Editor | editor | `🗄️stdio/📐️step/🔖️ap214/3️⃣cc3/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc4Editor | editor | `🗄️stdio/📐️step/🔖️ap214/4️⃣cc4/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc5Editor | editor | `🗄️stdio/📐️step/🔖️ap214/5️⃣cc5/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc6Editor | editor | `🗄️stdio/📐️step/🔖️ap214/6️⃣cc6/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StepAnyEditor | editor | `🗄️stdio/📐️step/🔖️ap214/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| TsvEditor | editor | `🗄️stdio/📑️tsv/🔖️iana/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| XlsxTransitionalEditor | editor | `🗄️stdio/📕️xlsx/🔖️ecma-376/🌉️transitional/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| XlsxStrictEditor | editor | `🗄️stdio/📕️xlsx/🔖️ecma-376/🔒️strict/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| XlsxEditor | editor | `🗄️stdio/📕️xlsx/🔖️ecma-376/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Pdf17Editor | editor | `🗄️stdio/📖️pdf/7️⃣1.7/🧱️base/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| IdmlEditor | editor | `🗄️stdio/📚️idml/🔖️8.0/✳️any/✏️editor/🦀️.rs` |
| DocxStrictEditor | editor | `🗄️stdio/📜️docx/🔖️ecma-376/📏️strict/✏️editor/🦀️.rs` |
| DocxTransitionalEditor | editor | `🗄️stdio/📜️docx/🔖️ecma-376/🔄️transitional/✏️editor/🦀️.rs` |
| DocxEditor | editor | `🗄️stdio/📜️docx/🔖️ecma-376/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| MdEditor | editor | `🗄️stdio/📝️md/🔖️commonmark/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| XmlValidEditor | editor | `🗄️stdio/📰️xml/🔖️1.0/✅️valid/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| XmlAnyEditor | editor | `🗄️stdio/📰️xml/🔖️1.0/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| PngEditor | editor | `🗄️stdio/📷️png/🔖️1.2/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| JpgBaselineEditor | editor | `🗄️stdio/📸️jpg/🔖️jfif-1.01/🧱️baseline/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| JpgAnyEditor | editor | `🗄️stdio/📸️jpg/🔖️jfif-1.01/🧾️document/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| AviEditor | editor | `🗄️stdio/📼️avi/🔖️1.0/🎛️hdrl/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| PptxTransitionalEditor | editor | `🗄️stdio/📽️pptx/🔖️ecma-376/🌉️transitional/✏️editor/🦀️.rs` |
| PptxStrictEditor | editor | `🗄️stdio/📽️pptx/🔖️ecma-376/🔒️strict/✏️editor/🦀️.rs` |
| PptxEditor | editor | `🗄️stdio/📽️pptx/🔖️ecma-376/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| WavEditor | editor | `🗄️stdio/🔊️wav/🔖️riff-pcm/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| TxtEditor | editor | `🗄️stdio/🔤️txt/🔖️utf-8/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| StlAnyEditor | editor | `🗄️stdio/🔺️stl/🔖️ascii/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| DwgAc1018Editor | editor | `🗄️stdio/🖊️dwg/4️⃣ac1018/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| DwgAc1024Editor | editor | `🗄️stdio/🖊️dwg/🔟ac1024/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| DxfAnyEditor | editor | `🗄️stdio/🖋️dxf/🔖️r12/📰️header/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| TiffBaselineEditor | editor | `🗄️stdio/🖼️tiff/🔖️6.0/🧱️baseline/✏️editor/🦀️.rs` |
| TiffAnyEditor | editor | `🗄️stdio/🖼️tiff/🔖️6.0/🧾️document/✏️editor/🦀️.rs` |
| DeflateEditor | editor | `🗄️stdio/🗜️deflate/🔖️rfc1950/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| ObjAnyEditor | editor | `🗄️stdio/🗽️obj/🔖️3.0/📐️geometry/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| GltfAnyEditor | editor | `🗄️stdio/🧊️gltf/🔖️2.0/♾️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| PlyAnyEditor | editor | `🗄️stdio/🧱️ply/🔖️1.0/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| JsonIJsonEditor | editor | `🗄️stdio/🧾️json/🔖️rfc8259/🛜️i-json/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| JsonAnyEditor | editor | `🗄️stdio/🧾️json/🔖️rfc8259/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioAnyEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/✉️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioFlowEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🌊️flow/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioAnimationEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🎞️animation/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioVideoEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🎬️video/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioModelEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🏛️model/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioTableEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/📊️table/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioCadEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/📐️cad/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioDocumentEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/📑️document/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioObjectEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/📦️object/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioPresentationEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/📽️presentation/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioAudioEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🔊️audio/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioValueEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🔢️value/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioTextEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🔤️text/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioMeshEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🔺️mesh/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioGraphEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🕸️graph/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioDrawingEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🖊️drawing/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioImageEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🖼️image/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioBrepEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🧊️brep/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SemioKitEditor | editor | `🗄️stdio/🧿️semio/🔖️v1/🧰️kit/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| BmpEditor | editor | `🗄️stdio/🪟️bmp/🔖️v3/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| NotePlayApp | editor | `🗒️note/🗒️note/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| Puzzle2dPlayApp | editor | `🧩️puzzle/◻️2d/🔖️1/✳️any/✏️editor/🧠️artifact-editor/🦀️.rs` |
| Puzzle5dPlayApp | editor | `🧩️puzzle/🖐️5d/🔖️1/✳️any/✏️editor/✍️artifact-editor/🦀️.rs` |
| Puzzle3dPlayApp | editor | `🧩️puzzle/🧊️3d/🔖️1/✳️any/✏️editor/🧩️play-app/🦀️.rs` |
| Block2dPlayApp | editor | `🧱️block/◻️2d/🔖️1/✳️any/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Block5dPlayApp | editor | `🧱️block/🖐️5d/🔖️1/✳️any/✏️editor/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Block3dPlayApp | editor | `🧱️block/🧊️3d/🔖️1/✳️any/✏️editor/🧩️play-app/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| HomeApp | editor | `🪐️space/🏠️home/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SpaceIndexEditor | editor | `🪐️space/🪐️space/🔖️1/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| SourcingCurationApp | editor | `🪵️sourcing/🗂️curation/🔖️1/✳️any/✏️editor/🧩️sourcing-app/🦀️.rs` |
| SpaceApp | app | `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/🧪️tests/🔬️unit/🦀️.rs` |

### Viewers
| App | Role | Test (under `✏️s/🔌️plugins/`, `🗿️artifacts`, `🏅️standards`, `🪆️subsets` left out) |
|---|---|---|
| WriterViewer | viewer | `✒️writer/✒️writer/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| EquationViewer | viewer | `➗️mathematical/➗️equation/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Wfc2dViewer | viewer | `🀄️wfc/◻️2d/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Grid2dViewer | viewer | `🀄️wfc/🔲️grid2d/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| BitmapViewer | viewer | `🀄️wfc/🖼️bitmap/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Wfc3dViewer | viewer | `🀄️wfc/🧊️3d/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Grid3dViewer | viewer | `🀄️wfc/🧱️grid3d/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Generation2dViewer | viewer | `🌀️procedural/🌀️generation2d/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Generation3dViewer | viewer | `🌀️procedural/🧊️generation3d/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| FlowViewer | viewer | `🌊️flow/🌊️flow/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| GisTerrainViewer | viewer | `🌍️gis/🏔️gisterrain/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| GisMapViewer | viewer | `🌍️gis/🗺️gismap/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| VcsViewer | viewer | `🌿️vcs/🌿️vcs/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| AnimatePresentationViewer | viewer | `🎞️animate/🎬️presentation/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| ShootingViewer | viewer | `🎥️shooting/🎥️shooting/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| PlaygroundViewer | viewer | `🎪️demonstrator/🎪️playground/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| SequenceViewer | viewer | `🎬️sequence/🎬️sequence/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Fem2dViewer | viewer | `🏗️fem/◻️2d/🔖️1/🌐️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Fem3dViewer | viewer | `🏗️fem/🧊️3d/🔖️1/🌐️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| BimModelViewer | viewer | `🏙️bim/🏢️model/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| ArchitectViewer | viewer | `🏛️architect/🏛️program/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Process3dViewer | viewer | `🏭️process/🧊️process3d/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| LowpolyViewer | viewer | `💠️lowpoly/💠️lowpoly/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| WiresViewer | viewer | `💡️reasoning/🔌️wires/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| FormsViewer | viewer | `📋️forms/📋️forms/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| LayoutViewer | viewer | `📏️layout/📏️layout/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| CadViewer | viewer | `📐️cad/📐️cad/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1990Viewer | viewer | `📕️norm/⚖️en1990/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Din18599Viewer | viewer | `📕️norm/⚡️din18599/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1997Viewer | viewer | `📕️norm/🌍️en1997/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Din16798Viewer | viewer | `📕️norm/🌬️din16798/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1991Viewer | viewer | `📕️norm/🏋️en1991/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1992Viewer | viewer | `📕️norm/🏛️en1992/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Vdi3805Viewer | viewer | `📕️norm/🏭️vdi3805/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Iso16757Viewer | viewer | `📕️norm/📇️iso16757/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1993Viewer | viewer | `📕️norm/🔩️en1993/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1994Viewer | viewer | `📕️norm/🧩️en1994/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Din4108Viewer | viewer | `📕️norm/🧱️din4108/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1996Viewer | viewer | `📕️norm/🪨️en1996/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1995Viewer | viewer | `📕️norm/🪵️en1995/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1999Viewer | viewer | `📕️norm/🪶️en1999/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| En1998Viewer | viewer | `📕️norm/🫨️en1998/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| PlaybookViewer | viewer | `📖️playbook/📖️playbook/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| ImperativeViewer | viewer | `📜️imperative/📜️procedure/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| RemodelingViewer | viewer | `📸️remodel/📸️remodeling/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| EnergyModelViewer | viewer | `🔋️energy/🔋️model/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| TrinityRewritingViewer | viewer | `🔱️trinity/♻️rewriting/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| TrinityJackViewer | viewer | `🔱️trinity/🔌️jack/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| DagViewer | viewer | `🕸️dag/🕸️dag/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| DrawingViewer | viewer | `🖍️draw/🖍️drawing/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| RasterViewer | viewer | `🖨️raster/🖨️raster/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| LasAnyViewer | viewer | `🗄️stdio/☁️las/🔖️1.0/🎩️header/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| HtmlViewer | viewer | `🗄️stdio/🌐️html/🔖️5/✳️any/👁️viewer/🦀️.rs` |
| EpwViewer | viewer | `🗄️stdio/🌦️epw/🔖️energyplus/✳️any/👁️viewer/🦀️.rs` |
| ZipIso21320Viewer | viewer | `🗄️stdio/🎒️zip/🔖️2.0/🌐️iso21320/👁️viewer/🦀️.rs` |
| ZipAnyViewer | viewer | `🗄️stdio/🎒️zip/🔖️2.0/🧱️base/👁️viewer/🦀️.rs` |
| Gif87aViewer | viewer | `🗄️stdio/🎞️gif/7️⃣87a/✳️any/👁️viewer/🦀️.rs` |
| Gif89aViewer | viewer | `🗄️stdio/🎞️gif/9️⃣89a/🧱️base/👁️viewer/🦀️.rs` |
| Mp4Viewer | viewer | `🗄️stdio/🎥️mp4/🔖️isobmff/✳️any/👁️viewer/🦀️.rs` |
| SvgTinyViewer | viewer | `🗄️stdio/🎨️svg/🔖️1.1/🔬️tiny/👁️viewer/🦀️.rs` |
| SvgBasicViewer | viewer | `🗄️stdio/🎨️svg/🔖️1.1/🔰️basic/👁️viewer/🦀️.rs` |
| SvgAnyViewer | viewer | `🗄️stdio/🎨️svg/🔖️1.1/🧱️base/👁️viewer/🦀️.rs` |
| Mp3Viewer | viewer | `🗄️stdio/🎵️mp3/🔖️mpeg1-layer3/✳️any/👁️viewer/🦀️.rs` |
| Ifc4AnyViewer | viewer | `🗄️stdio/🏗️ifc/4️⃣4/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3CobieViewer | viewer | `🗄️stdio/🏗️ifc/🔖️2x3/🏢️cobie/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3Cv20Viewer | viewer | `🗄️stdio/🏗️ifc/🔖️2x3/🤝️cv20/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3SavViewer | viewer | `🗄️stdio/🏗️ifc/🔖️2x3/🧮️sav/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc2x3AnyViewer | viewer | `🗄️stdio/🏗️ifc/🔖️2x3/🧱️base/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| Ifc4x3AnyViewer | viewer | `🗄️stdio/🏗️ifc/🔖️4x3/✳️any/👁️viewer/🦀️.rs` |
| BcfAnyViewer | viewer | `🗄️stdio/💬️bcf/🔖️2.1/🖊️markup/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| BinaryViewer | viewer | `🗄️stdio/💾️binary/🔖️raw/✳️any/👁️viewer/🦀️.rs` |
| CsvViewer | viewer | `🗄️stdio/📊️csv/🔖️rfc4180/✳️any/👁️viewer/🦀️.rs` |
| StepCc1Viewer | viewer | `🗄️stdio/📐️step/🔖️ap214/1️⃣cc1/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc2Viewer | viewer | `🗄️stdio/📐️step/🔖️ap214/2️⃣cc2/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc3Viewer | viewer | `🗄️stdio/📐️step/🔖️ap214/3️⃣cc3/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc4Viewer | viewer | `🗄️stdio/📐️step/🔖️ap214/4️⃣cc4/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc5Viewer | viewer | `🗄️stdio/📐️step/🔖️ap214/5️⃣cc5/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| StepCc6Viewer | viewer | `🗄️stdio/📐️step/🔖️ap214/6️⃣cc6/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| StepAnyViewer | viewer | `🗄️stdio/📐️step/🔖️ap214/🧱️base/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| TsvViewer | viewer | `🗄️stdio/📑️tsv/🔖️iana/✳️any/👁️viewer/🦀️.rs` |
| XlsxTransitionalViewer | viewer | `🗄️stdio/📕️xlsx/🔖️ecma-376/🌉️transitional/👁️viewer/🦀️.rs` |
| XlsxStrictViewer | viewer | `🗄️stdio/📕️xlsx/🔖️ecma-376/🔒️strict/👁️viewer/🦀️.rs` |
| XlsxViewer | viewer | `🗄️stdio/📕️xlsx/🔖️ecma-376/🧱️base/👁️viewer/🦀️.rs` |
| Pdf14XViewer | viewer | `🗄️stdio/📖️pdf/4️⃣1.4/🖨️x/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf14AViewer | viewer | `🗄️stdio/📖️pdf/4️⃣1.4/🗄️a/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf14Viewer | viewer | `🗄️stdio/📖️pdf/4️⃣1.4/🧱️base/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17UaViewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/♿️ua/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17HViewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/⚕️h/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17EViewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/📐️e/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17XViewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/🖨️x/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17AViewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/🗄️a/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17Viewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/🧱️base/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Pdf17VtViewer | viewer | `🗄️stdio/📖️pdf/7️⃣1.7/🧾️vt/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| IdmlViewer | viewer | `🗄️stdio/📚️idml/🔖️8.0/✳️any/👁️viewer/🦀️.rs` |
| DocxStrictViewer | viewer | `🗄️stdio/📜️docx/🔖️ecma-376/📏️strict/👁️viewer/🦀️.rs` |
| DocxTransitionalViewer | viewer | `🗄️stdio/📜️docx/🔖️ecma-376/🔄️transitional/👁️viewer/🦀️.rs` |
| DocxViewer | viewer | `🗄️stdio/📜️docx/🔖️ecma-376/🧱️base/👁️viewer/🦀️.rs` |
| MdViewer | viewer | `🗄️stdio/📝️md/🔖️commonmark/✳️any/👁️viewer/🦀️.rs` |
| XmlValidViewer | viewer | `🗄️stdio/📰️xml/🔖️1.0/✅️valid/👁️viewer/🦀️.rs` |
| XmlAnyViewer | viewer | `🗄️stdio/📰️xml/🔖️1.0/🧱️base/👁️viewer/🦀️.rs` |
| PngViewer | viewer | `🗄️stdio/📷️png/🔖️1.2/✳️any/👁️viewer/🦀️.rs` |
| JpgBaselineViewer | viewer | `🗄️stdio/📸️jpg/🔖️jfif-1.01/🧱️baseline/👁️viewer/🦀️.rs` |
| JpgAnyViewer | viewer | `🗄️stdio/📸️jpg/🔖️jfif-1.01/🧾️document/👁️viewer/🦀️.rs` |
| AviViewer | viewer | `🗄️stdio/📼️avi/🔖️1.0/🎛️hdrl/👁️viewer/🦀️.rs` |
| PptxTransitionalViewer | viewer | `🗄️stdio/📽️pptx/🔖️ecma-376/🌉️transitional/👁️viewer/🦀️.rs` |
| PptxStrictViewer | viewer | `🗄️stdio/📽️pptx/🔖️ecma-376/🔒️strict/👁️viewer/🦀️.rs` |
| PptxViewer | viewer | `🗄️stdio/📽️pptx/🔖️ecma-376/🧱️base/👁️viewer/🦀️.rs` |
| WavViewer | viewer | `🗄️stdio/🔊️wav/🔖️riff-pcm/✳️any/👁️viewer/🦀️.rs` |
| TxtViewer | viewer | `🗄️stdio/🔤️txt/🔖️utf-8/✳️any/👁️viewer/🦀️.rs` |
| StlAnyViewer | viewer | `🗄️stdio/🔺️stl/🔖️ascii/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| DwgAc1018Viewer | viewer | `🗄️stdio/🖊️dwg/4️⃣ac1018/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| DwgAc1024Viewer | viewer | `🗄️stdio/🖊️dwg/🔟ac1024/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| DxfAnyViewer | viewer | `🗄️stdio/🖋️dxf/🔖️r12/📰️header/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| TiffBaselineViewer | viewer | `🗄️stdio/🖼️tiff/🔖️6.0/🧱️baseline/👁️viewer/🦀️.rs` |
| TiffAnyViewer | viewer | `🗄️stdio/🖼️tiff/🔖️6.0/🧾️document/👁️viewer/🦀️.rs` |
| DeflateViewer | viewer | `🗄️stdio/🗜️deflate/🔖️rfc1950/✳️any/👁️viewer/🦀️.rs` |
| ObjAnyViewer | viewer | `🗄️stdio/🗽️obj/🔖️3.0/📐️geometry/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| GltfAnyViewer | viewer | `🗄️stdio/🧊️gltf/🔖️2.0/♾️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| PlyAnyViewer | viewer | `🗄️stdio/🧱️ply/🔖️1.0/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| JsonIJsonViewer | viewer | `🗄️stdio/🧾️json/🔖️rfc8259/🛜️i-json/👁️viewer/🦀️.rs` |
| JsonAnyViewer | viewer | `🗄️stdio/🧾️json/🔖️rfc8259/🧱️base/👁️viewer/🦀️.rs` |
| SemioAnyViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/✉️base/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioFlowViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🌊️flow/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioAnimationViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🎞️animation/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioVideoViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🎬️video/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioModelViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🏛️model/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioTableViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/📊️table/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioCadViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/📐️cad/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioDocumentViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/📑️document/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioObjectViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/📦️object/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioPresentationViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/📽️presentation/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioAudioViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🔊️audio/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioValueViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🔢️value/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioTextViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🔤️text/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioMeshViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🔺️mesh/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioGraphViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🕸️graph/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioDrawingViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🖊️drawing/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioImageViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🖼️image/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioBrepViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🧊️brep/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SemioKitViewer | viewer | `🗄️stdio/🧿️semio/🔖️v1/🧰️kit/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| BmpViewer | viewer | `🗄️stdio/🪟️bmp/🔖️v3/✳️any/👁️viewer/🦀️.rs` |
| NoteViewer | viewer | `🗒️note/🗒️note/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Puzzle2dViewer | viewer | `🧩️puzzle/◻️2d/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Puzzle5dViewer | viewer | `🧩️puzzle/🖐️5d/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Puzzle3dViewer | viewer | `🧩️puzzle/🧊️3d/🔖️1/✳️any/👁️viewer/🦀️.rs` |
| Block2dViewer | viewer | `🧱️block/◻️2d/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Block5dViewer | viewer | `🧱️block/🖐️5d/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| Block3dViewer | viewer | `🧱️block/🧊️3d/🔖️1/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` |
| HomeViewer | viewer | `🪐️space/🏠️home/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SpaceIndexViewer | viewer | `🪐️space/🪐️space/🔖️1/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` |
| SourcingViewer | viewer | `🪵️sourcing/🗂️curation/🔖️1/✳️any/👁️viewer/🦀️.rs` |

## 📋️ Declared actions of the m–z editors: description, approval, arguments

Source-level pass with `action-audit.py --plugins '^[m-z]'`. Nothing was compiled; edited files only passed `rustc -Zparse-crate-root-only`.
Counts exclude `historyEditDiscard` (framework verb the script does not know) and `norm.shortcut.*` (input audience set inside a helper).

| editor | agent actions | description before → after | approval before → after | args before → after |
|---|---|---|---|---|
| mathematical/equation | 7 | 0 → 0 | 0 → 0 | 1 → 0 |
| norm/din16798 | 29 | 2 → 0 | 0 → 0 | 0 → 0 |
| norm/din4108 | 29 | 2 → 0 | 0 → 0 | 0 → 0 |
| norm/iso16757 | 31 | 4 → 0 | 0 → 0 | 0 → 0 |
| norm/vdi3805 | 29 | 2 → 0 | 0 → 0 | 0 → 0 |
| playbook/playbook | 8 | 0 → 0 | 0 → 0 | 0 → 1 |
| procedural/generation2d | 15 | 0 → 0 | 0 → 0 | 3 → 0 |
| procedural/generation3d | 33 | 0 → 0 | 1 → 0 | 5 → 3 |
| process/process3d | 39 | 20 → 0 | 1 → 0 | 0 → 2 |
| puzzle/2d | 30 | 0 → 0 | 1 → 0 | 0 → 0 |
| puzzle/3d | 50 | 0 → 0 | 1 → 0 | 0 → 0 |
| puzzle/5d | 61 | 0 → 0 | 1 → 0 | 0 → 0 |
| raster/raster | 41 | 1 → 0 | 1 → 1 | 7 → 0 |
| remodel/remodeling | 32 | 0 → 0 | 2 → 0 | 0 → 0 |
| sequence/sequence | 14 | 0 → 0 | 0 → 0 | 3 → 0 |
| shooting/shooting | 45 | 0 → 0 | 1 → 0 | 2 → 0 |
| space/home | 15 | 0 → 0 | 1 → 0 | 2 → 1 |
| space/space | 12 | 0 → 0 | 0 → 0 | 3 → 0 |
| stdio/md | 8 | 6 → 6 | 0 → 0 | 0 → 0 |
| stdio/mp3 | 6 | 1 → 0 | 0 → 0 | 0 → 0 |
| stdio/mp4 | 6 | 1 → 0 | 0 → 0 | 0 → 0 |
| stdio/pdf | 6 | 3 → 0 | 0 → 0 | 0 → 0 |
| stdio/png | 11 | 5 → 0 | 0 → 0 | 0 → 0 |
| stdio/tsv | 5 | 0 → 0 | 0 → 0 | 1 → 0 |
| stdio/wav | 9 | 2 → 0 | 0 → 0 | 0 → 0 |
| trinity/jack | 9 | 0 → 0 | 0 → 0 | 2 → 0 |
| trinity/rewriting | 10 | 0 → 0 | 0 → 0 | 1 → 0 |
| vcs/vcs | 8 | 0 → 0 | 0 → 0 | 4 → 0 |
| wfc/2d | 30 | 3 → 0 | 0 → 0 | 14 → 7 |
| wfc/3d | 30 | 1 → 0 | 0 → 0 | 8 → 0 |
| wfc/bitmap | 24 | 1 → 0 | 0 → 0 | 7 → 3 |
| wfc/grid2d | 50 | 1 → 0 | 0 → 0 | 7 → 4 |
| wfc/grid3d | 34 | 0 → 0 | 0 → 0 | 13 → 9 |
| **total (78 editors)** | 1327 | 55 → 6 | 10 → 1 | 83 → 30 |

### Fixed
- Arguments: generation2d/3d, process3d, vcs, trinity jack/rewriting, writer, wires, space home/index, sequence, playbook, shooting, remodel, raster, mathematical; also `setStandardView` (shooting) and `addStepToSlot` (sequence), whose `command_args` on an action were silently dropped.
- Approval added: puzzle `openImportSnapshot` (same rule as D's `importDocumentRequest`/`loadModelRequest`), space `shareSpace`, `copyInviteLink`, `promoteToHubSpace`, `inviteMember`, `setVisibility`; mp4 and mp3 `cut-frames`; svg tiny strip.
- Descriptions: shared stdio snapshot verbs, iso16757 export, process3d, mp4/mp3 cut, wav insert, raster `importPngFile`, wfc grid2d `change-tile-symmetry`. wfc 2d canvas pointer events now have input audience.

### Remaining audit findings, judged not to be defects
- wfc args: declared through `action_args()` tables and helper functions the script cannot read. `ids`/`cells` of selection verbs are undeclared on purpose: omitted means the current selection.
- raster `importPng`: only opens a file picker and the committing action only adds a layer.
- md: verbs declared through constants the script cannot see.
- Other args: aliases the bridge also accepts, gesture plumbing (`phase`, `reason`, `windowId`), or flags defaulted by the bridge.

### Open and unverified
- Internal `commit-fill`/`commit-fill-solve` (wfc) still take a payload no agent can produce; they should probably not be agent audience.
- Stdio verbs declared through constants or lower-case ids are only partly covered by the script; docx/xlsx/pdf command args were not reviewed one by one.
- Not checked: whether a newly required argument makes the shell show a form where a key or menu entry dispatched without one; law tests that compare the destructive list or argument lists.
- Composed descriptors are older than these edits.

## 🎛️ Open points after the argument pass (keys, menus, forms)

**What a key, palette row or menu did with a newly declared argument** (from the code): React `actionRequiresStagedForm` and the wgpu shell open a staged form for any argument that is not hidden — required or not. So every newly declared argument turned a bare trigger into a form, and `.required()` alone decided nothing. Making arguments optional would not have restored the old behaviour.

- New builder `ActionArgDef::hidden()`: callers and agents see the argument (MCP lists it), no form asks a person for it.
- Applied to the arguments newly declared since `f7277870b18d` in both halves (≈585 definitions, plus the three flow generate-mode commands). Kept as visible forms: `renameVcs`, `changeCounter`, `changeStatus`, `changeNotes`, `setStandardView`, `setShotView`, `moveShots`, `applyShotStyle`, `importPngFile`, `exportJpeg`.
- Consequence to decide: verbs that never worked bare (`renameSpace`, `inviteMember`, …) are refused on a bare trigger as before; they get no form.
- cad `deleteObject`/`duplicateObject` `objectId` and shooting `deleteAsset` `asset_id` are optional with the default (selection / active asset) stated.
- Parity bug fixed: wgpu opened a form for hidden-only arguments (`args.is_empty()` in 7 files). Both now use `args_require_staged_form`; Rust twin of the React law added in the manifest command-resolution tests (the React law already exists).

**stdio**: docx, xlsx and pdf declarations checked against their bridges. One mismatch: pdf `move-page` `page` was optional while the bridge requires it (now required). pdf `extract-pages` writes files, so it now asks for approval. The csv/tsv/wav entries with neither description nor arguments in the scan are icon-name false positives of that scan, not verbs.

**Destructive/argument-list tests**: searched plugin tests; none enumerates a set that these changes contradict (space `createArtifact`/`inviteMember`, lowpoly `export-metadata.json`, fem hidden/required vectors, cad menu). No test edited. Not run.

**wfc `commit-fill`/`commit-fill-solve`**: the fill tool run emits them itself as its completion action; `keep-preview` is the by-reference path to keep the result. No new argument needed (agreed with C); the five editors' `commit-fill`(-solve) descriptions now say so in EN and DE. C reports WFC does not compile yet: 19 mounted files from g1-m20 are absent.

**Not verified**: nothing built or run; parse checks only. Parse check over changed files reported 11 failures (10 missing/moved files or `gen` under edition 2024, one unclosed delimiter in `🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🔬️unit/🦀️.rs`), none in a file this pass edited.

## 🔍️ Compile errors found by reading (changes since `f7277870b18d`, no build)

Method: public items of kernel, replication, value, ui, 2d (without font/scene plane), flow, neural, board/dag, plugin SDK, store, manifest, canvas and runtime compared with the base (`git show`); callers searched by name, argument count, struct literal and match arm; files changed since 15:30 scanned for duplicate items and keys. Skipped wfc, bim, fem, pixels/raster, hub, both shells. Text heuristics: they miss type changes, trait signatures and borrow errors.

**Fixed (all test code):**
- DAG host tests still used the old node layout (`DAG_COMPONENT_WIDTH`, `DagHost::should_paint_node_lod_icon`, one-argument `note_text_origin_x`, fixed note height).
- `FlowExtensionContributes` literals (flow context test, generation2d flow window test): `widgets`/`commands`/`settings` removed, five fields added.
- `World3dSceneMeshEntry` literal (world host unit-3): `layers_token`.

**No library caller broken** among what the comparison saw; no lost `Copy`, no duplicate Rust item in the scanned files.

**Open:**
- Generated TypeScript is behind its Rust schema: `🛂️manifest/🤖️generated/🪪️manifest` lacks `childSlots`/`commitWitnessVersion`, `📜️ui-contract` lacks `RowNest`. Its generator (`repo run @semio-tech/framework-rs:generate`) was not run because it may start Cargo.
- `🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json` has two different `definitions.operationCompletion` (the last one silently wins); already so at the base.
