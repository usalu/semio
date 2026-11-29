# Ledger update: coverage follows the verbs

Nothing below was compiled, built or run. Every edit is unverified until the coordinator's build.

## 1. Declared-verb law now probes commands

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs`
- New `DeclaredVerbOwner` (Action, App, Mode(id)), re-exported next to `DeclaredVerbBoot` (which gained an `owner`).
- `probe_declared_verbs_where` adds every app command and every mode command (framework-reserved ids skipped, so the injected Export/Import Document pair is not probed) after the window actions. A command is probed from the first window kind and dispatched through `dispatch_fixture_command` with an `app` or `mode` `CommandAddress`; the agent lane goes through `preview_addressed_command` (new `preview_command_fixture_on_original`).
- The boot example (`setActiveExample`) is booted as an action when declared as one, otherwise as the command.
- `assert_declared_verbs_honour_their_declarations` additionally refuses a declared command that no probe covers (vacuity guard).
- Verdict fixture `⚖️declared-verb-verdicts.json`: only its `why` text changed; the verdict is a pure function of the probe and independent of the owner.

Per-plugin laws:
- wires (💡️reasoning): `⚖️declared-verb-examples.json` and the 8-verb law restored byte for byte from HEAD (4 actions + addNode, addRelationship, deleteSelection, setActiveExample as commands; pin 8, `setActiveExample` agent divergence).
- flow: pin stays 28; added an assertion that the seven moved verbs are probed. Examples fixture unchanged (its `setActiveExample` boot now takes the command route).
- architect: the agent-lane divergence list is compared sorted (commands are probed after actions, so probe order changed). Pin stays 23.
- fem 3d and 2d: unchanged files; their `>= 30` / `>= 25` pins and the "every add/patch verb writes the document" loops now run against the commands.
- trinity jack agent-lane law: looks up `patchNodes` in `definition.commands`.
- writer, puzzle 2d/3d/5d `probe_agent_lane` batteries: unchanged; they name verbs that are now commands and resolve through the new probe.

## 2. Program matrix

- `🧪️tests/🧫️fixtures/🧮️program-matrix.json`: new `commandVerbs` (33 keys, `<plugin|kind>.<verb>`) and `hubKindCommands` (7 hub kinds). No verb dropped. `🧬️schema/🔣️.json` (`ProgramMatrixPinsV1`) requires both.
- Runner (`🧮️program-matrix/🟦️.ts`): `resolvePins` returns `commands`; new `clickCommandRow` (opens the footer Command panel, walks the category tabs, presses `command.<owner>.<verb>`), `clickVerbRow`, `isCommandVerb`; `runVerb`, `mutateUndoRedo` (new `commands` parameter), the pre-verb and `submitStagedVerb` (`command-<key>-execute`) follow the pin. Public package entry re-exports the new helpers.
- Reducer test gained schema refusals and a law that every command pin is a pinned verb or pre-verb.
- Callers: two-human `edit` and the viewer journey (command rows count as offered controls), stdio artifact acceptance (`edit.command`, schema, fixture rows set-info and set-run-period, example switch through the command row), hub document sweep and io matrix (createArtifact is a command; io pins gained `command` per export/import and `reachCommands`), wgpu collaboration (`runCommand`, block2d `.addHandleKind` through the footer Command panel).
- Not decided by pins: bitmap `change-seed` (hub kind `2d.wfcbitmap`) is pinned as a command on the group 4 statement; its editor source was not found.

## 3. MCP fixtures and tests

- The synthetic cad, note and draw descriptors of `🧪️tests/🧱️source-builders` now declare the verbs the real plugins moved as app commands (`split_commands`); `cad_actions()` and `note_actions()` still return all rows (counts unchanged).
- Capability ids `cad.editor.<verb>`, `note.editor.<verb>`, `draw.s.draw.drawing@1/*#editor.<verb>` became `.cmd.<verb>` for those verbs in the conformance fixture, `first-party-codecs.json`, dispatch, workspace, context, catalog, search and registry tests. The two tests that edited `window_kinds[].actions` (description census, audit regression) edit `app.commands`.
- Left alone: ids passed to the synthetic `capability(...)` helpers of the policy tests and the block routing test (no catalog behind them), and the `note.editor.deleteSelection` strings of the manifest agent-contribution tests.

## 4. React, WGPU, journeys

- Real product gap fixed: a viewer that declares `setActiveExample` as a command was not offered examples. React `appSwitchesExamples` and `appOffersRegisteredExamples` now read app and mode commands; WGPU `shell_offered_examples` likewise; vitest cases added; the WGPU example-picker fixture app declares the verb as a command.
- `🎬️window-actions-search-panes` fixture: only its explanatory text (the example row is no longer an Actions pane row).
- `procedural-descriptors` vitest: generation list verbs and `setActiveExample` asserted as commands; window scoping list reduced to the remaining actions.
- `agent-artifact-route` fixture and vitest already carry `plugin.app.cmd.*` cases; nothing to change. `🪑️set-active-example.json` is the shell reducer's own state fixture, unrelated to the verb.
- Not touched: draw journeys, remodel journey (`action.exportSnapshotFile`, `action.exportMediaFile` rows remain there and are commands now: the owner must switch them to the footer command row).

## 5. Validator-blocked verbs moved

`🏗️try-build-definition` accepts commands for keybindings, dialogs, introductions (verified by reading `command_scope_ids`). Space home: createStudio, importSpace, createSpace, deleteSpace, renameSpace, shareSpace, promoteToHubSpace, persistLocally are `app_command`s; their `window_kind_action_refs` entry is gone; keybindings and dialogs point at the commands. Space artifact: createArtifact (`command_args`), deleteArtifact, inviteMember are commands. Still actions: the host feeds applyDirectoryEventPage, applyLocalCatalogDocument, presenceHeartbeat, foldDirectoryEvents (host-dispatched; not moved without a build). Tests: home unit law rewritten, home `rust-package-commands` reads `app.commands`.

## 6. exportMediaFile / exportSnapshotFile

Every declaration is `media_file_export_command_definition` (remodel manifest, stdio pdf 1.7 native-save). group 4's "kept as action" note is obsolete. The pdf 1.7 unit law searched `actions`; it now requires exactly one command and no action.

## 7. Viewers

React already hides mutation commands for a viewer (`isMutationKindDefinition` in the command bar scope). Added the declaration-time rule in `try_build_definition`: a viewer app that declares a mutation command (app or mode) is refused. WGPU and MCP catalog compile do not filter by role; they now inherit the declaration rule. No viewer source declares one (grep).

## 8. Generated component descriptors (coordinator addition)

- `🌎️hub/🧩️compositions/<name>/🧩️component/🔣️.json` is GENERATED next to its binary `🛂️.descriptor.semio` by the component build (`🔌️plugin/🖨️describe/🏗️component-build`, `DESCRIPTOR_JSON_FILENAME` and `DESCRIPTOR_PACK_FILENAME`; decoded pair-equality is checked by `catalog-verification/🧬️descriptor-pair`). Hand edits desync the pair.
- Regenerate after the build, one per composition: `repo run semio-hub-<name>-component:component` (names: writer mathematical wfc procedural flow gis vcs animate shooting demonstrator sequence fem bim architect process lowpoly reasoning forms layout cad norm playbook imperative remodel energy trinity dag draw raster stdio note puzzle block space sourcing; 35 compositions). The host fixture twin is `@semio-tech/framework-plugin-host-test-component:component`. Check without writing: `@semio-tech/os-plugin-describe-rs:test-fresh-component`. Real target names: `repo run <project>:component --dry-run`.
- remodel's hand edit was wrong (it desynced the JSON from its descriptor pack: it also changed `manifest.label` to a localized object). Restored byte for byte from HEAD; regenerate it with the others.
- `panel_pipeline` removed from remodel's terminology (`🗣️terminology/🦀️.rs`); no other reference exists.
- The space plugin check `rust-package-commands` reads the regenerated JSON.
- `schema-catalog.json` and `.md` (`🦑️repo/🔨️modules/📚️library`) quote the `ProgramMatrixPinsV1` description: regenerate with the catalog generator, not by hand.

## What could not be verified

Everything: law compilation (iterator clone of the command chain, `CommandInvocation`, `new_catalog` field moves), probe counts and divergence pins of flow (28), architect (23), wires (8), fem and puzzle, the agent-lane behaviour of command previews, the footer command row ids used by the matrix and journeys (`command.<owner key>.<verb>`, `command-<key>-execute`, tab `command.category.<category>`), the synthetic MCP catalog (search ranking, audit and routing over commands), the hub sweep and io matrix, and the regenerated descriptors.
