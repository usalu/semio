# Command Migration Recipe (action -> command)

Rule (product owner): an ACTION affects just the current window (camera, a canvas gesture). A COMMAND affects the complete artifact (more than one window).
A migrated verb keeps its id, its `ArtifactApp::command_from_action` arm and its handler. Only the declaration moves; the framework resolves the surface dispatch.

## What the framework now does for you

| Surface | Before | After |
|---|---|---|
| React funnel (`🧭️input-funnel`), panel row, inspector, canvas, context menu, drop, keybinding, MCP agent route | id not an action -> refused `undeclared-action` | id is resolved ONCE (`resolveProgramCommandAddressV1`: active mode, then app; plugin-scope commands never resolve, the guest has no plugin command registry) and goes through `handleCommand` |
| WGPU shell (`dispatch_action`) | only app commands | same resolver (`resolve_declared_command_address`: mode, app) |
| Host effect `dispatchAction` from the guest | app commands only | mode commands too (`hostEffectInvocationV1` takes the resolved address) |
| Guest `dispatch_command` | typed commands | same path; kind/label/progress/typing fall back to the command declaration |
| MCP catalog | `plugin.app.<id>` | `plugin.app.cmd.<id>` (mode: `plugin.app.mode.<mode>.<id>`) |
| Validator (`try_build_definition`) | - | an id declared as action AND command is refused (`app-definition.invalid ... both action and command`) |

An action and a command may never share an id. The old declaration is still accepted today; remove it when you add the command.

## Before / after per builder call

| Before | After |
|---|---|
| `.mutation("addLayer", label)` | `.mutation_command("addLayer", label, "document")` (also on `EditorBuilder`; `ViewerBuilder` has `view_command`/`shell_command` only) |
| `.view_action("setActiveExample", label)` | `.view_command("setActiveExample", label, "document")` |
| `.shell_action("exportJson", label)` | `.shell_command("exportJson", label, "transfer")` |
| `.action_with(ActionDefinition::new(id, label, ActionKind::Mutation, "icon").with_args(a).with_in_palette(false).with_category("x"))` | `.command(CommandDefinition::new(id, label, "x", "icon", ActionKind::Mutation).with_args(a).with_in_palette(false))` |
| `.action_with(ActionDefinition { keys: Some("mod+k".into()), ..base })` | `.command(CommandDefinition::new(..).with_keys("mod+k"))` |
| `.action_with(def.destructive().audience(a).describe(d).use_when(p))` | `.command(def.destructive().audience(a).describe(d).use_when(p))` (same methods) |
| `.action_args(id, args)` | `.command_args(id, args)` |
| `.action_describe/.action_use_when/.action_audience/.action_destructive/.action_interactive_job/.interactive_jobs` | unchanged (they already search commands and mode commands) |
| `.window_kind_actions(kind, vec![ActionDefinition ..])` for a whole-artifact verb | `.command(..)` and delete the entry from the window kind |
| `.window_kind_action_refs(kind, vec![ActionRef::new(id)])` | delete the ref (a ref to a non-action fails `references undeclared action`) |
| `.keybinding("mod+k", "id")`, `DialogDefinition` submit/cancel/choice `ActionRef`, introduction interactions, tutorial action events | unchanged: `try_build_definition` accepts an id declared as app command, as any mode's command or as a framework command; the funnel resolves it at runtime |
| mode scoped verb | `.mode_command("mode", CommandDefinition::..)` |
| `ActionDefinition::input_event()/chrome()` | not for commands; keep gestures as actions; chrome verbs become `.audience(CapabilityAudience::Chrome)` |
| `ActionDefinition::with_staging(body)` | commands have no staged body; no production plugin uses `with_staging`, and dialogs carry their own `args`, so none is needed now |

Not affected: `ArtifactApp::command_from_action(action, ..)`, `handle`, effects `Effect::DispatchAction { action }`, guest `ctx.dispatch_action(id)`, history rows (kind and label fall back to the command), `ContextMenu::action(id)`.

## Categories (open set; footer tabs)

- `document`: whole-document verbs (addLayer, insertItem, formatDocument, loadDocumentJson, setActiveExample, clear, resetGrid).
- `transfer`: import, export, save, open, download, media/snapshot export.
- `history`: whole-artifact history verbs.
- `appearance`, `settings`: artifact-wide look and configuration (not the window camera).
- `play`, `focus`, `download`, `users`, `settings` already used by existing app commands; reuse them when the verb fits, do not invent near-duplicates.

## Tests, fixtures and ledgers that usually change

1. Plugin editor/viewer unit tests asserting `app.actions` / `window_kinds[].actions` contain the id: assert `commands` instead.
2. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/⚖️declared-verb-verdicts.json` and the probes of `assert_declared_verbs_honour_their_declarations`: the probed verb now lives under commands; the capability address changes (`plugin.app.cmd.<id>`).
3. `🧑‍💻dev/🧪️tests/🧫️fixtures/🧮️program-matrix.json` (`pluginVerbs`: addLayer, addNode, addStep ... are dispatched as actions through a window): a command is dispatched app-scoped, keep the verb only if it is a window action.
4. `🌉️mcp/🧪️tests/🧫️fixtures/🧠️conformance/🔣️.json`, catalog fixtures and capability ids in agent tests: `plugin.app.id` -> `plugin.app.cmd.id`; framework verbs deduped under `framework.*` stay.
5. `🎚️scalar-config-cohort.json` and similar source lists keyed by file, not by verb: only touched when the declaring file moves.
6. React: `agent-artifact-route` fixtures (`commandCases`), panel row/inspector tests that assert `undeclared-action` for a command id; `host-effect-invocation` fixture when a mode or plugin command is re-armed.
7. WGPU parity fixtures (`🎛️example-picker-and-role-groups`, `⌨️wgpu-chord-example-role-parity`, `🧫️fixtures/🪑️set-active-example.json`): the example switch now arrives as a command; the visible example memory is unchanged.
8. Window actions panes (`🎬️window-actions-search-panes`): the verb leaves the per-window action pane and appears in the footer command panel under its category.

## Checklist per plugin

1. Move the declaration (table above), pick the category.
2. Delete `window_kind_action_refs`/`window_kind_actions` entries of the id.
3. `try_build_definition` must pass (no id in both lists).
4. Update the tests and ledgers above.
5. Run the plugin tests and the framework suites (`repo test <project>`), then the React funnel tests.

## Framework verbs now commands

`exportArtifactDocument`, `importArtifactDocument` (every app) and `saveArtifactFile`, `openArtifactFile` (apps with a natural file codec, `mount_natural_file_commands`) are framework-injected commands (category `transfer`, audience Chrome, kind Shell) on every app. The shell still performs them; the guest refuses them as `framework.document-transfer.shell-owned`, now on the command port too.

## Verified (final state)

Run, real numbers:
- vitest in jsdom (hand-built policy, temporary include config, deleted afterwards), 17 files, 289 tests, all green: `💾️save-unavailable-hint` (4), `🧲️pane-eligibility` (4), `💾️natural-scope`, `🧭️command-funnel` (6 incl. viewer-read-only, undeclared refusal, Save/Open performed by the shell), `📤️checked-media-export`, `💾️media-export-and-natural-files`, `📣️command-categories-and-dispatch`, `🎛️command-panel`, `🔒️shell-option-locks`, `🗣️dialog-origin`, `⌨️keybinding-route` (8, real `KeyboardEvent`), `⌨️window-scope`, `🎬️row-action-admission`, `🛡️runtime-admission`, `🪪️window-action-panel`, `♿️action-argument-gate`, `🏷️window-chrome-ribbon`.
- bun via `repo test-file`: `agent-artifact-route` 29 pass, manifest `🧭️command-resolution` 11 pass, `wgpu-extension-dispatch` 23 pass, 0 failures; earlier `operation-fault-settle` 6 pass and `host-effect-invocation` 10 pass (not re-run after the last edits, which do not touch them).
- Save hint: Save and the hint share `programTimeTravelActiveV1(history, resolveSyncTargetSession())`; the test uses a spawned program in time travel with an idle primary and the reverse.

NOT run (no cargo, no browser): every Rust change and test (manifest resolver + fixture test, `🔬️pane-eligibility`, `CommandDefinition` additions, validator and its three tests, guest fallbacks, `shell_owned_verb`, builder forwarders, MCP dedup, wgpu `dispatch_action`/`dispatch_app_keybinding`/`route_app_keybinding_v1` and the parity test `⌨️keybinding-route-laws`, natural-file `natural_row`/`declared_fields`, `mount_natural_file_commands`), and the stdio browser acceptance test.
Known regeneration: the host and hub component descriptors (`🧩️component/🔣️.json` + `🛂️.descriptor.semio`) still list export/import (and, for codec apps, save/open) as actions until regenerated (see below).

## Keybindings on commands

`routeAppKeybindingV1` (React, `🏛️ShellHost/⌨️window-scope`) and `route_app_keybinding_v1` (wgpu) decide a matched chord: editable field -> suppressed; bound id resolves as command -> dispatched app-wide through the funnel; else the window-owner rule (hinted no-op when no mounted window owns it). Fixture `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json`; TS test `🧪️tests/⌨️keybinding-route` (8 pass, with a real `KeyboardEvent` and a real `<input>` target); Rust twin `🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws` (uncompiled).

## Regenerating derived component descriptors

Read from the code and project graph, NOT run by me:
- `🖥️host/🧪️testing/🧩️component/🔣️.json` + `🛂️.descriptor.semio`: `repo run @semio-tech/framework-plugin-host-test-component:component` (the `component` target the host `test` and `owned-instance-check` targets depend on; its driver is `🔌️plugin/🏗️build/🧩️driver-stages` `ComponentScript`, which builds the wasm component and emits both files next to the crate).
- `🌎️hub/🧩️compositions/<name>/🧩️component/🔣️.json` + `🛂️.descriptor.semio`: `repo run semio-hub-<name>-component:component` per composition (cargo package `semio-hub-<name>-component`; the `<name>-plugin` test targets depend on exactly this target, e.g. `semio-hub-bim-component:component`).
- Lowest level, one component by hand: `repo run @semio-tech/os-plugin-describe-rs:describe -- <component.wasm> --out <dir>` (writes `🛂️.descriptor.semio` and `🔣️.json` to `<dir>`).
- Check without writing: `repo run @semio-tech/os-plugin-describe-rs:test-fresh-component`.
Never hand-edit the JSON: its binary `.descriptor.semio` twin and the component receipt must be re-derived together. If a target name is refused, `repo run <project>:component --dry-run` prints the real one.

## Save/Open file are commands too

`natural_file_command_definitions` (manifest, codec args from `semio_plugin_decl_app::natural_file_command_definitions`) mounts `saveArtifactFile` / `openArtifactFile` as app commands (category `transfer`, Shell, chrome audience, hidden codec args). Shell-owned: React funnel performs them (`saveNaturalFile`/`openNaturalFile`), wgpu `dispatch_session_command` hands them to `dispatch_action`'s native route, the guest refuses them (`shell_owned_verb`). `naturalFileFormatV1`, wgpu `natural_row` and `declared_fields`/`natural_reference` read the declaration from actions, app commands and mode commands. They are no longer in `FRAMEWORK_RESERVED_ACTION_IDS` (React, Rust, `🎬️window-actions-search-panes` fixture: 22 -> 18) and no longer in the window Actions pane; the footer command panel (`transfer` tab) lists them, MCP lists them under `framework.*`. Acceptance: `🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser` clicks the footer command row (`hasCommandRow`, `clickCommandRow`), not `action.*` pane ids (not run: needs the browser stack).

The "Save unavailable while history is active" hint now lives on the command row: `buildCommandCategoryTree`/`buildCommandCategoryTabs` take an optional `unavailableReason(entry)`; `useCommandState` answers it for `saveArtifactFile` while the program has a time-travel session (same `file-save-history-active` text, en/de, `aria-disabled`, sr-only text, no click). The action-pane plumbing (`saveUnavailableDescription` in `buildActionCategoryTree`, `ActionPaneSlice`, `🟠️mode-windows`) is deleted. Command rows whose arguments are all hidden (Save, Open, media export) now fire on click instead of expanding a form (`actionRequiresStagedForm`).

## Audit of the other framework-injected ActionDefinitions (final)

Rule: only what can render in a window's Actions pane or utility row and is not window-local becomes a command. Data: the real describe output of the host fixture component plus the definitions.
- History family (`undo`, `redo`, `commitCheckpoint`, `createAlternative`, `switchAlternative`, `checkoutCheckpoint`, `revertToCommand`, `historyEditBegin|Input|UseSelection|Withdraw|Accept|Discard|Finalize|Commit|Back|Exit|CancelReplay|Rerun`): stay framework History (kind `history`, own rail). All 19 verified as `history` kind in the fixture. FINDING: the claim held only for wgpu (`resolve_window_actions` -> `action_is_panel_eligible`); the React pane filtered by `inPalette` alone and listed undo, redo, commitCheckpoint, createAlternative, switchAlternative, checkoutCheckpoint in every window. Fixed: TS twin `actionIsPanelEligibleV1` + `resolveWindowPaneActionsV1` (action-bus), used by `windowActionPaneNode`. Tests: shared fixture `🛂️manifest/🧪️tests/🧫️fixtures/🧲️pane-eligibility.json` (15 handcrafted rows), read by the Rust law `🧪️tests/🔬️pane-eligibility` (manifest, uncompiled) and the vitest `🧪️tests/🧲️pane-eligibility`, which additionally checks the real host descriptor (the crate must not include it: source boundary).
- Never render in a pane or utility row (`inPalette: false` in their definitions, and/or excluded by eligibility), so they stay as they are: `setActiveTool`, `setActiveUtility` (the tool/utility rails own them), `startIntroduction`, `startTutorial`, `recordTutorial` (os commands in the footer own the user entry), `setHistoryCommandFilter` (history panel), `noteShellCommand` (internal note), `cancelTypedOperation` (task/progress chrome), `hostEvent`, `toolRun*` (kind history, `inPalette: false`, tool-run panel).
- Render in the pane and are window-local, stay actions: `copy`, `cut`, `paste`, `clearSelection`, `selectAll`, `setSelectionMode`, `setInteractionGranularity`; `fitGraph` (a window's camera). `interactionSelect`/`interactionHover` are raw dispatch verbs, never in the palette.
- Commands (done): `exportArtifactDocument`, `importArtifactDocument`, `saveArtifactFile`, `openArtifactFile`, `exportMediaFile`, `exportSnapshotFile`.
No framework-injected action remains that renders in a pane and is not window-local.
