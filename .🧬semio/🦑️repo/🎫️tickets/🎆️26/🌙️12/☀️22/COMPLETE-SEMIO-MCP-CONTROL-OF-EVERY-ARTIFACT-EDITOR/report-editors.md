# 🧾 Report: every editor kind through the semio MCP server

## State (2026-12-23 16:30)
- **0 of 100 editor kinds are fully proven.** `s.note.note` ran on set 1 (table below): editing, durability, selection, undo, checkpoint, alternatives, checkout, history filter, import and validate pass.
- Samples (draw, flow, wfc, cad, forms, block, stdio-media) are building, one plugin per queue turn (`sample-wave.sh`; draw from the copy, all others from `sets/1/src`); `sample-live.sh` runs the harness on each built one.
- The full wave waits for the coordinator's signal (`model-wave.sh`).

## `s.note.note` on set 1 (gateway, catalog and note model of `.cache/native-mcp/sets/1`, 15:50 to 16:09)
| check | result | cause | known |
| --- | --- | --- | --- |
| 32 other checks (with `durability`, `selection`, `undo`, `checkpoint`, `alternative`, `checkout`, `history-filter`, `import`, `validate`) | pass | | |
| `inferences`, `inference-job` | n/a | the kind declares none | |
| `camera` | fail | app-level view verb: "window kind * does not own action setCamera" | known: app-scope view verbs (gateway agent, set 2) |
| `redo` | fail then, pass in the dry run since | harness fault: it compared content stamps, which cover the history; the document JSON was identical | known: stamp becomes content-only in set 2 |
| `export` | budget | "the document load reached its wall budget" after 163 s | known: slow reopening |
| `reopen` | fail | state and history differ after reopen; the history loses a leading entry without edit id | slow reopening is known; **the lost entry is new** |
| `revert` | fail then, pass in the `--only` rerun | harness fault: it reverted to one entry only, which was the current state | |
| `restore` | fail | harness fault: it restored an edit that was still applied; fixed to restore an undone edit, live rerun pending | |
| `actions` | ran to action 9 of 42 and ended without a message | cause unknown, rerun below | **new** |

Harness changes from this run: `undo`, `redo` and the document change of `action` compare the document JSON (a change only inside a child artifact is not seen and counts as no change); `revert` tries up to three entries; `restore` undoes first when nothing is undone.

## Note's broken actions, explained (set 1, `probe-slow-action.mjs`)
- `moveBlock`, `duplicateBlock`, `patchBlocks`, `deleteBlock` end in 4 to 6 s (30 to 40 guest turns) on a block that exists. There is no dependence on a mounted view: "the note has no block harness" is the guest refusing the harness's placeholder id `harness`.
- Real fault 1, gateway: the refusal (`mutation.target-missing`, also `app.command.invalid-args`/`-payload`) was answered `INTERNAL`. Fixed in live (`map_fault`, fixture `guest-refusal-cases.json`); the build copy gets it with `python3 apply-guest-refusal-codes.py .cache/native-mcp/src`. Not compiled yet.
- Real fault 2, gateway and guest, open: a refused preview ends the guest turn with an error, the gateway discards the instance (`exchange-turns`, `if outcome.is_err() discard_instance`), and the next call reloads the document: 36 to 46 s and about 220 turns instead of 4 s, on a one-block note. That is what the harness saw as `TIMEOUT` on the actions after a refusal. It affects every editor that refuses a command.
- Harness: actions now get ids the document holds (dry run only since).

## `draw` on set 1: the document cannot be created
- UI and context checks pass; `artifact_create` ends `BUDGET_EXCEEDED` after 211 s (the gateway's 210 s instance-open budget), so no other check ran. `note` takes 2.7 s.
- Alone with the guest profiler (`probe-create.mjs`): 0 command turns, 3 poll turns, about 594 M guest instructions, stopped before the instance lifecycle was acknowledged (`poll stage=0, loan header=Some(152)`). The document was never touched, so it is not the load loop, the genesis document or decoding. It did not end, so no factor to note is known. note: 59 M instructions in all.
- Cause by the source: the composition calls `plugin_exports!` without `prepare`. Only `note` and `wfc` have it, so only they ship `📦️actor.semio` (the assembled plugin, 22 MB for note); every other component assembles its whole plugin in the interpreter at each instance open. Not yet proven by a rebuilt draw.
- Fix (live, not compiled): `plugin_exports!` has one form and always exports the preparation, so no composition can leave it out; the build copy gets it with `apply-actor-preparation.py`. Why the option existed: it was added on 2026-11-21 (b4927d2c) as an opt-in while only `note` (later `wfc`) had been tried with an assembly that must call no host; the macro states no reason and has no fallback.
- Compositions: 52 = 35 plugins + 17 extensions; 33 + 17 lacked it. Wave: 33 plugins and 14 extensions of this folder plus `playbook-module-procedural`, whose `extension_exports!` with apps now exports it too. Not in the wave: `process`, `sourcing`, three pdf shards.
- Risk, by reading only and not complete: the preparation answers only `insecure-seed` and `get-random-u64`. A search for clock, environment, file, output and thread calls in plugin sources found none on an assembly path that could be traced; unproven are `norm` (`lane-clock`, incremental session threads), `ifc` identity (clock), `space` catalogue documents (clock) and the extension path. The describe step names the refused import (`actor preparation requested <module>::<name>`). `model-wave.sh` builds these kinds first.
- Proof on `draw` against set 1 not possible cheaply: the frozen source shares its units with the build copy by absolute path, and the copy has moved on (119 of 2179 units have changed sources, among them framework base crates, so most units would rebuild). It comes with set 2, `draw` first.
- Store: component 129 to 183 MB, actor image 22 MB (`note`; `draw` not yet known), descriptor under 1.5 MB: about 200 MB per plugin, 9 to 10 GB for 46 more, with 19 GB free; the build folder (7.8 GB) comes on top.
- Memory: the gateway held about 1.2 GB with draw and about 300 MB with note (seen by the coordinator). What fills it is not measured. Component on disk: draw 179 MB, note 129 MB, stdio-media 183 MB.

## Roster against the wave (`check-roster-owners.py`)
- All 100 editor kinds are assigned to exactly one package, 50 packages in all; the check applies the gateway's ownership rule to the catalog of set 1 and finds no difference and no editor kind outside the roster.
- Corrected: `s.process.process3d` and `s.sourcing.curation` were assigned to `demonstrator`, which declares both apps a second time. The gateway gives them to `process` and `sourcing` (the demonstrator's copy yields to the plugin that publishes the kind), so those two models are needed. Both compositions have descriptors and pass the model plan's dry run; whether they compile is not known (no check of them has run). They come last in `model-wave.sh`.
- The three pdf shard components hold no editor kind of their own: they are factory shards of the `stdio-pdf` component for the browser (no committed descriptor, not in the catalog). The one `stdio-pdf` component links all three shard libraries, so the wave builds `s.stdio.pdf` with its 10 editor apps as one. The gateway code does not read factory shards.

## Set 2 interfaces against the plugins (by reading, before the fleet check)
- Compared the integrated copy (channel 27) with `sets/1/src`: public signatures and types changed in the framework, then searched `✏️s` and `🌎️hub`. No plugin code outside tests needs a change: the two new `VcsError` variants are matched nowhere exhaustively; the new `PluginApp` and initialization-authority methods have defaults; no plugin reads `plugin.internal`, sends `SendMessage` payloads, builds `"*"` action addresses, names ReadState parts or calls the changed store commit and replacement functions; `write_archive` and `snapshot_pack` hits are the plugins' own functions (the store's `write_archive`, which now returns bytes, is called by plugin tests only).
- Changed plugin files in the copy: the stdio artifact tree and its law, and the `note` and `wfc` compositions (macro argument dropped).
- `process` and `sourcing`: none of the above, lockfiles match in the plan's dry run. Reading cannot show that they compile.

## The wave: rebuilds and disk (2026-12-23 20:15)
- Cause of the dependencies compiling again at 19:39: `prune-builds.py` kept the newest two units per package name. A package has one unit per feature set, profile and target (717 packages need more than two, `serde` 14), `native-cargo.sh` pruned before every build under 17 GB free, and the description step pruned once more. No unit is deleted for having siblings any more; the wave removes only packages no later plugin compiles (`MODEL_REMAINING`). Confirmation by a build with the fingerprint log: queued. Proof on two lean plugins: in the wave.
- The wave builds from the build copy, write-protected and stamped (`protect-source.sh`, `source-stamp.mjs`); it stops when the stamp changes. It deletes `b/debug` first, `b/live` stays.
- Local models are kept transparently compressed on macOS (component 125 MB to 25 MB, actor 22 MB to 4 MB; same bytes to every reader).
- Disk course over the 50 packages (unit sizes measured in the present build folders, start 27 GiB free): lowest 18.3 GiB while building `wfc` (38 of 50), end 32 GiB; from 26 GiB free: lowest 17.3. The repository's watermark is 13.5 GiB. Without the compression the lowest point is 12.2 GiB. `process` and `sourcing` have no unit graph yet and are assumed.

## The wave: link memory and stops
- **Heavy links peak above their reservation on this machine.** note's link peaked at 5.4 GB, the governor can grant about 2.6 GB at best (16 GB host, 3276 MB floor), so the peak is never booked and the memory guard can still stop such a link.
- What the wave does instead (`link-plan.mjs`): reserve min(peak, 3072, spare), never under 1536; a heavy link runs alone (`.cache/native-mcp/heavy-link.lock`, waited for by `native-cargo.sh` and the harness), starts at 6144 MB available or after 10 minutes anyway, with 6 link threads (2 threads gave no lower peak and 2.6 times the time: 668 s and 6053 MB footprint against 257 s with 6). A stopped build is repeated once, then once at the end. Before the heavy block the wave waits up to 10 minutes while more than 6 GB of swap are in use.
- Every link is measured (`time-link.sh`): peak and seconds with the thread count go to `wave-status.txt`.
- Why 26 packages are heavy: the prototype profile links with thin LTO by default; the lean ones (no LTO) are an opt-in list in the profile schema. It is no requirement of a component: release builds link every component lean by default. What a lean build of a heavy package costs in size and speed is not measured (the two cannot be compared across different packages: note thin 129 MB, draw lean 179 MB).
- Tested without building (`test-wave.mjs`); reservation, lock and measurement not yet seen live.

## The wave: lean against thin, and the unit proof
- The two component profiles differ in `lto` only (`component-lean` off, `prototype-component` thin; opt-level s, debug 0, 16 codegen units, same strip and flags). The unit's `lto` is part of its identity, so the two share no component units (note and draw: 653 package names in common, 15 units): switching a package to lean changes compile time and disk, not only the link.
- `-Z threads=0` twice: the source tree sits below the repository, so Cargo merges the `rustflags` of both `.cargo/config.toml`. It reaches host units only in builds without `--target` (the descriptor emitter); component builds have theirs without. These are separate units, not one switching.
- Lean link of note for the comparison without touching the source: `MODEL_LEAN=1` (native-models.mjs appends `lto="off"`), as the item `note-lean` of the wave, into `local-models/note-lean`. For the heavy packages the wave reads `🗑️generated/editors/wave-link-profile` ("lean"), so the stamp stays valid; the schema list is edited after the wave.
- Proof in the wave: a snapshot of all unit folders before and after every package; if one of the first two compiles an existing shared unit again, the wave stops.
- Only a finished plugin's own component units are removed, never host units. With that rule alone the two unit sets do not fit the disk: from 27 GiB free the course ends at 6.0 GiB (watermark 13.5). The lean block alone ends at 17.2, the heavy block alone at 16.2.

## The wave: decided way (2026-12-23 evening)
- Lean everywhere if `note-lean` passes (at most 5 % more instructions for loading 0, 1 and 7 edits, undo and prepare, nothing failing): `🗑️generated/editors/wave-link-profile` with `lean`, read once at the boundary; the schema list goes into live then and into the copy after the wave; the lean note replaces the heavy one after a short acceptance (`MODEL_LEAN=1 AGAIN=--again NATIVE_FIRST=1 sh editors-queue.sh wave model:note`).
- Otherwise, or with no verdict when the last lean package is finished: the lean component units (by profile hash, never host units) are removed at the boundary, free space before and after in `wave-status.txt`. Lean repeats come before the boundary.
- No package starts under 15 GiB free.
- **Open point for the final merge:** `-Z threads=0` reaches host units of builds without `--target` twice, because the build copy sits below the repository and Cargo merges both `.cargo/config.toml`.

## The wave: gateway turns and the disk before the start
- A file `🗑️generated/editors/gateway-request/<name>` with the path of a source clone makes the wave build that gateway between two packages into `.cache/native-mcp/gateway-<name>` (live profile, b/live), at most one after every third package; the result and the link's peak memory go to `wave-status.txt`, a failure does not stop the wave. The copy and its stamp are not touched. Tested with a made-up build.
- Disk before the start (21:20, measured): 16.6 GiB free, b/debug 8.5 GiB, so about 25 GiB at the start. Estimated course: thin verdict, lean block ends at 16.1 (lowest 13.6 at `norm-eurocode-structural`), the boundary frees 11.6, end 21.9; lean verdict, lowest 13.5 at `energy`, end 14.5. The wave starts no package under 15 GiB, so from 25 GiB it would stand still near the end of the lean block. From 27 GiB every package stays above 15.

## The wave: check requests
- `🗑️generated/editors/check-request/<number>-<name>.json`: `{"source": "<clone>", "action": "check"|"test", "packages": ["…"], "manifest": "aggregate-without-bim/Cargo.toml", "filter": "<test name>", "minutes": 10}` (`manifest`, `filter`, `minutes` optional). Between two packages the wave runs at most one request, alternating with the gateway turns, in the order of the number. It builds in `b/night` and `t/night` (stopped at 5 GiB together, or 10 minutes after Cargo's first line, or after an hour without a turn), writes `check-<name>.log` and one line in `wave-status.txt`, and goes on in any case. Processed files move to `done/`. Tested with made-up runs. A check starts only after the boundary has removed units or while more than 20 GiB are free, and a package that lacks room removes `b/night` first.

## Framework verbs in the harness (dry run only, live with set 2)
- The 23 note actions reported as "not published" are published as `framework.<id>`; a search for one owner drops them. `capabilities` now asks the plugin and `framework`, and counts plugin, framework and missing.
- New checks: `clipboard` (copy, paste, cut, paste, with the fragment carried in the call), `history-edit` (discard, then withdraw a past mutation and commit; once per plugin), `tool-runs` (start, pause, step, resume, abort, dismiss; 16 kinds declare tool runs). Undo, redo, checkpoints and alternatives are left to `history_apply`.
- The argument and answer field names these checks expect (`editId`/`entrySeq`, `fragment` or `clipboard`) are taken from the code and not yet confirmed live.

## Earlier live results (before edits worked)
| kind | ui-state | ui-command | ui-surface | context | conversation | job | capabilities | create | open | snapshot | document-json | document-dsl | schema | config | windowConfigs | children | conflicts | draft | windows |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| s.note.note | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass |
| s.stdio.avi | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass |

Not yet run to an end for either kind: selection, camera, action, action-cancel, subscription, transaction, undo-token, history-get, undo, redo, checkpoint, alternative, checkout, history-filter, revert, restore, conflict-resolve, inferences, inference-job, export, import, validate, reopen, actions, typed. Those runs were stopped: each edit hit the 60 s command budget.

## What fails: edits
Measured with `turn-cost.mjs` on s.note.note (optimised gateway):
- first `artifact_state` (loads the document): 44 s, 52 command turns, 57 poll turns, about 0.8 s per poll turn;
- second `artifact_state`: 2.8 s, 9 turns;
- `action_prepare`: `BUDGET_EXCEEDED` after 60 s and 106 to 111 command turns (about two document loads); `action_invoke` is never reached.
- Debug gateway: 105 s for the first `artifact_state` (60 poll turns, 1.75 s each), `action_prepare` also over budget after 68 turns.
- The cost per turn is constant, not quadratic: a load turn runs about 51 million guest instructions (3.9 million once idle). Sampled: about 60 % of the busy thread is the wasm interpreter, about 30 % decoding the turn result. The coordinator's performance agent found about 90 % of guest instructions in the live-cleanup pump.

## Harness (`all-editors.mjs`)
- Covers state, config, windows, selection, camera, every agent action, history (undo, redo, checkpoint, alternative, checkout, revert, restore, filter), conflicts, inferences, export and import, transactions, subscriptions.
- A failed precondition is `fail`, not `n/a`. A call ended by `BUDGET_EXCEEDED` makes the check `budget` and one that waits for a human makes it `approval`, both counted apart (the harness never approves); after three such actions in a row the rest of the sweep is recorded as not tried.
- Every check records its seconds and each call with its seconds; `table.md` lists median and longest time per tool.
- Dry run against the live tool schema: every call fits. The build copy's `HistoryApplyInput` has no `idempotencyKey`, which the harness now sends: copy that schema into the copy between builds before judging history checks.

## Fixes made for the live route
- `ui_command` arguments are read from the catalog field `arguments` (harness).
- `patchFlowWidgets.field` published a pick list although the command also reads `param:<type>:<name>`, `function` and `port:…`; it is now a pattern, with a fixture and a test (live only, not compiled). Other editors: no second case found (draw, note, dag, trinity, block checked).
- din16798 `mut-zones` manifest had lost a dependency; `model-window-world` test dependency added (bim).
- Build tooling: `native-models.mjs` resolves a live module with a missing import from the copy, keeps a component until its model verifies (`test-packing.sh`), builds in two steps, prunes only plugin-owned units.

## Model build estimate (46 remaining)
Unit graphs of all 48 plugins: 6,946 distinct units; after `puzzle` most plugins add 10 to 370 (`remodel`, `norm-energy` over 800). The link step is 4 to 10 min per plugin; all 46 are about 7 to 8 hours of build time, plus queue waits.

## Not verified
- Every check listed above as not run, on every kind.
- Plugin check round 11 and `check-bim` (round 14) are queued, no result yet; bim has never been type-checked.

## Catalog declarations (check of the `semio_os_mcp_capabilities` failures against source)
The three failing tests (`gateway-rest.log`) audit the committed descriptors, which are stale. Checked against source:

Changed in source (live and build copy, not compiled yet):
- stdio `snapshot_edit_commands`: `removeSnapshotValue` and `replaceSnapshotSource` are declared destructive.
- raster: `exportPng` and `exportJpeg` declared destructive (the copy already had `exportPng`); `importPngFile` described (en, de).
- draw: `importImage` described (en, de).
- process3d (also the demonstrator's process app): `dropStep` is `Input` audience; agents have `moveStep` (order) and `updateStep` (input piece).

Already right in source, only the descriptor is stale: stdio-pdf page verbs (destructive and described), xlsx `remove-worksheet`, table row/column removal, gis, bim exports and arm verbs, forms `updateForm`, draw and space deletions, playbook `exportPreviewGlb`, energy, norm (`removeItem`, `deleteEntities`, viewport verbs; keyboard, touch and handle routes are `Input`), png paint verbs, wfc (`clear-pins` is no longer declared).

Open disagreement, not resolved in either direction: `effective_policy` (catalog audit) already makes every `delete`/`remove`/`clear`/`replace`/`reset` mutation destructive with approval at run time, whatever the source declares, and the test demands the declaration. `contract.md` asks for human approval only for conflict discard, plugin uninstall or quarantine and whole-document replacement. So an agent is asked to approve undoable single removals today. Declaring the flag changed no behaviour; the run-time rule stays as it is (coordinator, 2026-12-23): loosening a gate is the user's decision. The numbers are below.

## Verbs that need a human approval (for the user's decision)

Counted over the committed descriptors of the 100 editor kinds (stale until the builds refresh them) with the run-time rule of `effective_policy`; one verb counts once per kind. **777 of 7287 agent verbs need approval, in 100 of 100 kinds. 378 of them are undoable edits.**

| class | verb occurrences | distinct verbs | of them matched by the delete/remove/clear/replace/reset names |
| --- | --- | --- | --- |
| undoable edit | 378 | 163 | 337 |
| whole-document replacement | 205 | 8 | 90 |
| outside history (shell or view) | 157 | 5 | 3 |
| writes a user file | 37 | 29 | 0 |

Undoable edits, verb (number of kinds): `removeSnapshotValue` (37), `deleteSelection` (16), `deleteEntities` (15), `removeItem` (15), `reorganize` (6), `textEdit` (6), `removeStep` (5), `cut-frames` (4), `delete-rule` (3), `delete-tile` (3), `edit` (3), `importSnapshot` (3), `remove-column` (3), `remove-row` (3), `removeGeneration` (3), `removeWidget` (3), `delete-slot` (2), `deleteLayer` (2), `deleteTargetVolume` (2), `deleteTile` (2), `importSnapshotJson` (2), `removeBlock` (2), `removeSelection` (2), `ClearFenestrationGlazingConstruction` (1), `DeleteAirLoop` (1), `DeleteAnnualSchedule` (1), `DeleteBattery` (1), `DeleteConstantSchedule` (1), `DeleteConstruction` (1), `DeleteDailySchedule` (1), `DeleteDaylightZone` (1), `DeleteElectricalLoadCenter` (1), `DeleteEquipmentGain` (1), `DeleteFault` (1), `DeleteFenestration` (1), `DeleteHumidistat` (1), `DeleteIdealLoadsSystem` (1), `DeleteInfiltration` (1), `DeleteLightingGain` (1), `DeleteMaterial` (1), `DeleteMechanicalVentilation` (1), `DeleteOutdoorAirSystem` (1), `DeletePeopleGain` (1), `DeletePlantLoop` (1), `DeletePvSystem` (1), `DeleteRefrigerationSystem` (1), `DeleteRoomAirModelAssignment` (1), `DeleteSetpointManager` (1), `DeleteShadingSurface` (1), `DeleteShwSystem` (1), `DeleteSizingObject` (1), `DeleteSolarThermalSystem` (1), `DeleteSpace` (1), `DeleteSpaceList` (1), `DeleteSurface` (1), `DeleteThermalEnclosure` (1), `DeleteThermostat` (1), `DeleteTimeSeriesSchedule` (1), `DeleteWaterSystem` (1), `DeleteWeeklySchedule` (1), `DeleteZone` (1), `DeleteZoneEquipment` (1), `RemoveAirLoopTerminalZone` (1), `RemoveAnnualScheduleHoliday` (1), `RemoveAnnualScheduleRule` (1), `RemoveConstructionLayer` (1), `RemoveElectricalLoadCenterBattery` (1), `RemoveElectricalLoadCenterPv` (1), `RemoveOutputVariable` (1), `RemovePlantLoopEquipment` (1), `RemoveSpaceListMember` (1), `RemoveThermalEnclosureZone` (1), `ReplaceAirflowNetwork` (1), `ReplaceDailyScheduleHourlyValues` (1), `ReplaceFenestrationVertices` (1), `ReplaceSetpointManagerKind` (1), `ReplaceShadingSurfaceVertices` (1), `ReplaceSurfaceVertices` (1), `ReplaceTimeSeriesScheduleValues` (1), `changeSchema` (1), `clear-pins` (1), `clear-weather-file` (1), `clearConditions` (1), `clearDense` (1), `clearElevationSource` (1), `clearGeoProducts` (1), `clearMeshResult` (1), `clearOverlays` (1), `clearPageDrawing` (1), `clearResult` (1), `clearSeam` (1), `clearSparse` (1), `clearTiles` (1), `clearTracks` (1), `curationRemove` (1), `delete` (1), `delete-surface` (1), `delete-zone` (1), `deleteArtifact` (1), `deleteAttraction` (1), `deleteBlock` (1), `deleteEdge` (1), `deleteFastener` (1), `deleteFeature` (1), `deleteObject` (1), `deleteRule` (1), `deleteTargetRegion` (1), `deleteVirtualFileSystemNode` (1), `discardResponse` (1), `forceLayout` (1), `importProgram` (1), `importRegistersCsv` (1), `importSvg` (1), `openDocument` (1), `pin-preview` (1), `pin-solution` (1), `remove-embedded-file` (1), `remove-named-destination` (1), `remove-page` (1), `remove-palette-color` (1), `remove-worksheet` (1), `removeAppInstance` (1), `removeClassification` (1), `removeCompatibilityRule` (1), `removeElement` (1), `removeGcp` (1), `removeGrip` (1), `removeGripKind` (1), `removeHandle` (1), `removeHandleKind` (1), `removeNode` (1), `removeOverlayFeature` (1), `removeParameter` (1), `removeProperty` (1), `removeQuestionOption` (1), `removeRegisterItem` (1), `removeRepresentation` (1), `removeSelectedStep` (1), `removeStepAt` (1), `removeStream` (1), `removeVectorField` (1), `removeVortex` (1), `removeVortexKind` (1), `removeWorkshopMachine` (1), `reorganizeWorkflow` (1), `replace-image` (1), `replace-page` (1), `replace-page-pick` (1), `replace-page-text` (1), `replaceDocument` (1), `replaceSnapshotJson` (1), `resetGrid` (1), `resetPlaceholderMesh` (1), `resetRule` (1), `resetSnapshot` (1), `runQuery` (1), `seedGrid` (1), `setLhsJson` (1), `setRhsJson` (1), `setSource` (1), `setSpecJson` (1), `setStock` (1), `setText` (1).

"Undoable" is read from the declaration (a `mutation` verb that is not a whole-document load by name); no live undo has proven it.

## Description findings of stdio-pdf and norm, by family

- stdio-pdf, 91 verb names: all are declared with a description in source (window actions, view actions from the `descriptions` table, snapshot verbs).
- norm, 60 verb names: 22 are described in source; 36 are the tails of `norm.shortcut.*`, `norm.handle.*` and `norm.touch.*` routes, which are `Input` audience; `diagramSelect` and `diagramToggleTable` exist nowhere in source. All stale descriptors.

## Parse check

`rustfmt` parses the changed flow, draw, raster, stdio and process3d files without errors. That is not a type check.

## Stale-copy sync, repaired (2026-12-23)
The sync of live files into the build copy was wrong for two parts: live is built against framework APIs the copy does not have (step geometry: `write_wireframe`, `Brep::wire_edge_ids`; wfc: `set-solve` and diff trait signatures, `ArtifactDocumentPayload`, `settled_snapshot`, `NodeGraphEditRow::Author`). Both are back to their state before the sync, own earlier edits included (`apply-sync-repair.sh`, run between builds). Consequence: the newer live wfc edits of this ticket are not in the copy and stay uncompiled; they need the framework of live.
The other synced files (generation3d keybinding, bim viewer fixture, din16798 `mut-zones` manifest) use nothing the copy lacks. `metadata-check` could not judge plugin crates here (2 of 69 wfc crates check in either state, for lack of artifacts); only the errors new with the sync were read.

## Live run of `s.note.note` (2026-12-23 about 11:30 to 12:30)

Gateway `gateway-live` of 10:41, note model of 11:16. **29 pass, 12 fail, 1 over budget, 2 not applicable** of 44 checks. The `durability` checks were added afterwards and have not run.

| check | result | seconds | note |
| --- | --- | --- | --- |
| ui-state | pass | 0.53 |  |
| ui-command | pass | 0.129 |  |
| ui-surface | pass | 0.094 |  |
| context | pass | 0.037 |  |
| conversation | pass | 0.023 |  |
| job | pass | 0.048 |  |
| capabilities | pass | 0.022 |  |
| create | pass | 6.413 |  |
| open | pass | 0.24 |  |
| snapshot | pass | 42.111 |  |
| document-json | pass | 14.242 |  |
| document-dsl | pass | 0 |  |
| schema | pass | 0 |  |
| config | pass | 0 |  |
| windowConfigs | pass | 0 |  |
| children | pass | 0 |  |
| conflicts | pass | 0 |  |
| draft | pass | 10.171 |  |
| windows | pass | 0.212 |  |
| action | pass | 19.352 |  |
| selection | fail | 12.647 | gateway: a framework verb was routed as a plugin capability (fixed in source, needs a new gateway) |
| camera | fail | 22.342 | gateway: a declared view verb went the `action_invoke` route (fixed in source, needs a new gateway) |
| action-cancel | pass | 89.75 |  |
| transaction | pass | 15.124 |  |
| undo-token | pass | 14.662 |  |
| subscription | pass | 13.485 |  |
| history-get | pass | 4.702 |  |
| undo | fail | 13.965 | history verbs: gateway never runs spawned jobs (reliability agent) |
| redo | fail | 0 | follows undo |
| checkpoint | fail | 10.513 | spawned jobs (reliability agent) |
| alternative | fail | 14.314 | spawned jobs (reliability agent) |
| checkout | fail | 2.193 | follows checkpoint |
| history-filter | fail | 62.421 | history verb, INTERNAL (reliability agent) |
| revert | fail | 302.036 | timed out: calls get slower with every edit |
| restore | fail | 302.8 | timed out: calls get slower with every edit |
| conflict-resolve | pass | 0.507 |  |
| inferences | n/a | 0.19 | the kind declares none |
| inference-job | n/a | 0.033 | the kind declares none |
| export | budget | 175.452 | over budget: same slowness |
| import | fail | 302.031 | timed out: same slowness |
| validate | pass | 12.092 |  |
| reopen | pass | 577.976 |  |
| actions | fail | 1688.602 | moveBlock: guest refuses a command that emits nothing (`original preview terminal outcome is absent`; runtime agent). deleteBlock, duplicateBlock, patchBlocks, loadDocumentJson, nudgeSelection: timed out (slowness) |
| typed | pass | 0 |  |

### Seconds per tool call in that run

| tool | calls | median | longest |
| --- | --- | --- | --- |
| action_cancel | 1 | 0.026 | 0.026 |
| action_invoke | 13 | 5.547 | 9.349 |
| action_prepare | 25 | 9.086 | 302.055 |
| artifact_create | 1 | 6.413 | 6.413 |
| artifact_export | 1 | 175.452 | 175.452 |
| artifact_open | 3 | 0.271 | 0.371 |
| artifact_snapshot | 6 | 42.11 | 290.565 |
| artifact_state | 6 | 13.957 | 302.031 |
| artifact_validate | 1 | 12.092 | 12.092 |
| capabilities_describe | 43 | 0.016 | 0.75 |
| capabilities_search | 1 | 0.022 | 0.022 |
| conflict_resolve | 1 | 0.504 | 0.504 |
| context_resolve | 1 | 0.037 | 0.037 |
| conversation_reply | 1 | 0.023 | 0.023 |
| history_apply | 4 | 8.249 | 62.42 |
| history_get | 10 | 2.712 | 302.799 |
| history_redo | 1 | 2.474 | 2.474 |
| history_undo | 1 | 1.043 | 1.043 |
| inference_list | 2 | 0.19 | 0.19 |
| job_cancel | 1 | 0.026 | 0.026 |
| job_get | 1 | 0.021 | 0.021 |
| transaction_begin | 2 | 0.022 | 0.022 |
| transaction_commit | 1 | 2.154 | 2.154 |
| transaction_rollback | 1 | 0.021 | 0.021 |
| ui_command | 1 | 0.039 | 0.039 |
| ui_dialog_open | 1 | 0.034 | 0.034 |
| ui_focus | 1 | 0.029 | 0.029 |
| ui_reveal | 1 | 0.031 | 0.031 |
| ui_state | 2 | 0.53 | 0.53 |
| view_apply | 3 | 0.237 | 12.429 |
| view_get | 3 | 9.912 | 10.171 |

## Rerun of `s.note.note` on the 12:24 gateway (selection, camera, history; about 13:30)
| check | result | seconds | cause |
| --- | --- | --- | --- |
| action, history-get | pass | | |
| selection | fail | | wrong target id in the old check: the guest drops a raw block id and keeps `note-play-block:<blockId>` (gateway agent, verified on `gateway-rel1`); not a lost session state as first reported. The check now picks a `selectAll`-listed id; not rerun. A dropped pick answers `NOT_FOUND` in the gateway agent's next set, not compiled |
| camera | budget | 75 | `AppCommand seq 416 reached its wall budget` (slowness) |
| undo, checkpoint, alternative | fail | 4–6 | `spawned job: the guest could not run its framework.reserved.tool job … original host operation admission refused the guest producer` (gateway, reliability agent) |
| redo, checkout | fail | | follow undo and checkpoint |
| history-filter | fail | 52 | guest refuses its turn |
| revert | fail | | no history entry carries an `entrySeq` |
| restore | fail | | follows undo: nothing was withdrawn to bring back |

Both `view_apply` fixes of this ticket and of the gateway agent are one version in live and copy. A gate was added on top: a declared view or shell verb that runs in the view session now passes the same scope and approval check as a framework verb (it skipped it), with the law `every_verb_of_the_view_session_is_gated`. Not compiled.
The durability checks and the long checks wait for the next gateway.

## FEM 3D editor: Draw Solid compiles (2026-12-23, 20:50)

**Cause.** Draw Solid was half migrated. The mutation had its `🧬️mutations` folder, descriptor, payload schema and text and binary codecs, but `🫧️transient/🦀️.rs` still declared an inline `SetDraft` and mounted none of them. The play app called `scene_with_progress`, which did not exist, and passed the utility id where the armed flag is expected. Plus one wrong import, one `to_string` argument and one missing trait import.

**Completed** (`fem-draw-solid/apply.py <root> [--check|--revert]`, applied to live; for the build copy it is with the integrator):

- the transient mounts `🧬️mutations` (`SetFootprintDraft`) and both codecs
- the model window has `scene_with_progress`, used by `render_with_progress` and by Draw Solid
- the editor crate declares what the mutation derive names (`semio-framework-schema-state`, `semio-os-command`, `semio-os-store-one-item`), with the edges in the ✏️s, fem 3d and hub locks

**Proven:** remote `check` for wasm32-wasip2 of `semio-s-artifact-fem-3d-editor` and `semio-hub-fem-component` from a patched clone of the build copy, exit 0 (`🗑️generated/fem-draw-solid/204036/cargo.log`); `cargo metadata --locked --offline` of the hub workspace exit 0.

**Open:**

- a check, not a build: nothing was linked, run or clicked through in a shell
- tests: the 8 `draw_solid` lib tests pass on a worker (new law over four fixture cases included); the other tests of the crate were not run
- the stand-alone fem 3d lock is corrected in live; the ✏️s lock fails `--offline` only for a crate missing from the local registry
- details and file list: `report-fem-draw-solid.md`

## Cold opens of the note, Dec 24 (gateway-final-trace-2, measured)

| Note build | 0 edits | 1 edit | 7 edits | 32 edits |
|---|---|---|---|---|
| digest (64 bytes a step), 06:49, load 6–8 | 15.0 s, 1 697 units | 30.4 s, 5 302 | 146 s, 36 610 | stopped at 21 min, 340 967 units, unfinished |
| batch (+ displaced, replay batching, longer turns), 11:12, load 2–4 | 8.5 s, 1 110 | 10.2 s, 1 911 | 39.0 s, 9 007 | 355 s, 76 257 |

- Replacement before the members (batch): 427, 1 051, 7 100, 69 600 units — fits 427 + 615·n + 48·n², so still quadratic in the edits.
- Answers on the 7-edit note (digest and batch builds): the opened state equals the old note's (document, revision, rows, checkpoints, alternatives, stamp); undo, redo and a new edit are right; after reopen the rows are the same and the cursor goes 11 → 9 (session counter; preexisting).
- `replay-batch` has no green law: the batch build is for measuring only.

## Open from the revision and window work

- `window-history-refusal/apply.py` is in `store-b`; its law is a row of the shared batch, not yet run.
- `stable-revision/`: `host.py` is applied only inside the held turn `try.sh` (not yet run); `guest.py` waits for the store's `history_facts()`; `law.mjs` needs a note build with both.
- Harness: no third-party packages needed any more (`mcp-stdio.mjs`, `published-schema.mjs` with the repository's schema validator as second choice).
