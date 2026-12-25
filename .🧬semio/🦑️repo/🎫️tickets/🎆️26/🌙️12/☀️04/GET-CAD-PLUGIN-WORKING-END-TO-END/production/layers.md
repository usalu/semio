# 🗂️ Layers, groups, colour and material (audit gaps 8, 10, 24)

Nothing was compiled or run in Rust or TypeScript. Short names as in `brief.md`.

## Design
- **Layers** are parent-document state: `CadSnapshot.layers: Vec<CadLayer {id, name, color?, material?, hidden, locked}>` (order = layer order; `skip_serializing_if` empty, so committed fixtures stay canonical). `CadDiff.layers` is a keyed list delta with a patch.
- **Mutations** (binary tags 26–33, in the `🕸️nodes` crate): `create-layer`, `delete-layer`, `rename-layer`, `reorder-layer`, `change-layer-hidden`, `-locked`, `-color`, `-material`; each with its concrete inverse.
- **Objects**: `CadObject.styling {layer?, node?, color?, material?}`, stored in the element's `cad` property set in the pane's model child (same lane as `visible`/`locked`). At most one layer and one node by construction.
- **Delete layer** does not rewrite objects: a dangling id counts as unassigned, and undo restores the assignment.
- **Inheritance** (`cad_presented_objects`): own colour → own material's colour → layer colour → layer material's colour → typology colour. A hidden layer hides, a locked layer locks. Own `visible`/`locked` still apply.
- **Material** is a catalogue of seven presets (`CAD_MATERIALS`, English and German names, colour, metallic, roughness).
- **Display and picking**: editor scene (instances, meshes, pick overlay and pick targets, gumball) and viewer use the presented objects; the edit-mode `SceneLanes` cache is now keyed on the layers too. Snapping skips hidden-layer objects.
- **Export**: glTF/GLB get one material per colour/material (linear `baseColorFactor`); STEP gets `STYLED_ITEM`s appended (`cad_step_with_colors`, leaves the file unchanged if its solid items do not match the solids one to one). `brep:out` now goes through the same path.
- **Commands**: `addLayer`, `renameLayer`, `setLayerColor`, `setLayerMaterial`, `setLayerHidden`, `setLayerLocked`, `moveLayer`, `deleteLayer`. Assignment is `patchObject`/`patchSelection` with field `layer`, `node`, `color`, `material` (`none` clears).
- **Panels**: artifact panel "Layers" section (only when layers exist; hide, lock, move selection here; click selects). Inspection: layer editor, "Add layer" in the empty summary, layer/node/colour/material pickers for selected objects, "move selection here" and member list for a node.

## Files
- Schema: `ANY/🧬️schema/{📸️snapshot,🔺️diff,🧬️mutations}` (Rust, JSON, GraphQL, proto, TypeScript), `🧬️schema/{🦀️.rs,🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}`, `📐️geometry/🦀️.rs`, eight new leaf folders, `🕸️nodes/🦀️.rs`, `🖥️scene-compute` (`pane_world_solids_of`).
- IO: `🚪️io/🦀️.rs`, text grammars, binary protocol and op source, SQLite (`cad_layer`), `🕸️hubs` (drop notice), `world-scene`, `🗃️archive-assembly`, `🔮️oracles/🔣️.json` (kind list only).
- Editor/viewer: `🎮️commands/🗂️layer` (new), `⌨️command-from-action`, `🧭️app-manifest`, `🧵️retained-command-tools`, `🪟️editor-and-interaction-scope`, `🗄️artifact-store-preparation`, `🧰️kit`, `🗣️terminology`, both panels, `🎭️modes/✏️edit`, `🏗️construct` and `apply-transformation` (keep/initialise styling), viewer shape window.
- Tests: `🧪️tests/🧫️fixtures/{🗂️layers,🎨️appearance}` (JSON + Python oracle), `🧬️mutations/🧪️tests/🔬️layers`, `🚪️io/🧪️tests/🔬️appearance`; `styling` added to `CadObject` literals in existing tests.

## Untested
- **Run:** only the two Python oracles, with system Python and local stand-ins for `jsonschema` and Pillow (neither is installed; I did not download them). So the third-party check itself has **not** happened. All edited JSON files parse.
- **Not compiled:** all Rust and TypeScript.
- **Assumed:** the React and wgpu renderers honour the instance `color` for CAD objects (the wgpu scene bridge does, by reading); selection highlight stays visible on an authored colour; colour inputs and selects render in tree rows; the STEP writer emits solid items in solid order; three row actions fit a tree row.

## Open
- **Compile blocker seen on disk, not mine:** `🚪️io/🦀️.rs` names `#[path]` files that did not exist when I looked: STEP, glTF, OBJ, STL import and export serializers and the PNG export. Possibly another agent's work in progress.
- The per-kind matrices (`🧪️tests/📐️mutate-cad-1`, committed mutation fixture quartets, oracle manifests, snapshot and diff SQLite fixtures) are not extended for the new kinds. Tests that enumerate every command or retained tool may need the eight new ids.
- The TypeScript engine below `✏️editor/⚙️engine` has no layer behaviour, only the schema parsers.
- No material choice carries into OBJ, STL, PLY, DXF, DWG; import does not read colours or DWG layers back.
- Locked layers, like locked objects, block picking and the gumball, not commands addressed by id.

## Follow-up (2026-12-24, after the first build)

Nothing below was compiled.

1. **`📐️mutate-cad-1` covers the eight layer mutations.** 8 applied, 6 no-op and 8 rejected vectors (`layers-vectors.py` wrote them), oracle catalog and manifest rows, feature examples, Rust adapter lists, Python second implementation. `tests_layers` also replays the applied vectors through `CadMutation`; `outcome-vectors` picks up the others.
   - **Run** with the repository Python: `layers-oracle-run.py` (loads the test host as `semio_repo_test`, expands the feature): 120 of 120 scenarios pass. The layers and appearance oracles pass with the real `jsonschema` and Pillow, so the "stand-ins" note above no longer holds.
   - Not run: `repo` test/parity for the case (the Rust adapter needs a build).
2. **Crate split** (`split-layer-crate.py`): new `semio-s-artifact-cad-cad-mut-layers` (`🧬️mutations/📚️layers`), leaf files unmoved. Consumers (aggregate, commands, transform tool, unit test) import it directly; no re-export from the node crate. CAD workspace `Cargo.toml`, the CAD, aec-building, bridge and hub `Cargo.lock`, `📋️build-owners.json` updated. `repo limits` (run): both crates fine. `check-seams.py`: no finding in it (the remaining ones are IFC import and two arity lines).
3. **Annotation colour:** `World3dDimension/Angle/Marker/Leader` have an optional `color` (`#rrggbb`, replaces the tone): JSON schema, Rust record, codecs and validation, TypeScript codec, React overlay, wgpu painter; existing literals (cad, norm, wfc) got `color: None`. CAD annotations, their handles and the active-plane mark take their layer's colour (else its material's); a selected one keeps the selection tone. The framework's world3d-modelling fixture has a valid and an invalid coloured case (read by the Rust and TypeScript suites, not run; checked here against the JSON schema with Python `jsonschema`).
