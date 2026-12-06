# CAD Plugin Asset Fixes

Scope: `✏️s/🔌️plugins/📐️cad` plus the `✏️s/🧑‍💻dev/📐️cad` tests. Answers `asset-audit.md`. Scripts live in this folder: `🐍️fix-machine-labels.py`, `🐍️fix-attribute-ids.py`, `🐍️apply-id-references.py`, `🐍️fix-typology-wiring.py`, `🐍️fix-concrete-interactions.py` (all idempotent: other agents overwrote some of these edits once, rerun them if a file regresses), `🐍️orphans.py` and `🐍️verify-asset-fixes.py` (read-only checks).

## 1. Broken relative paths (dev tests)

- Fixed 4 real breaks (wrong `../` depth, files were two resp. three levels deeper than the author assumed):
  - `🧱️brepjs/.../〰️curve-commands/🟦️.ts` and `📐️geometry/.../🔁️model-space-and-transformations/🟦️.ts`: `🎮️play/🔣️.json` fixture, now 8 `../`.
  - `🧠️semio/.../🧪️semio-tech-cad-js-spatial-kernel-semio/🟦️.ts`: `🧱️linear-prism` fixture, the `🔨️modules/🌐️spatial-kernel/.../🧠️semio/🟦️.ts` source read and the `BREP_INVOKE_CATALOG_PATH` catalog directory, now 7 `../`.
- Two audit hits were false positives and are unchanged: `🧭️vitest-routing/🔣️.json` `config` resolves relative to its `project` (not to the json), and `tsBuildInfoFile` is a generated cache path.
- The first two files are not runner-owned helpers (`repo test-file` refuses them: "imports none and is owned by nobody"); they run through their owners `🧪️semio-tech-cad-js-brepjs/🟦️.ts`, `🧪️semio-tech-cad-js-core-vec/🟦️.ts` and the spatial-kernel-semio file itself.

## 2. German labels

- `📚️examples/⚙️machine/🔣️.json` was a stale generated snapshot (`LocalizedLabel` is the declared type of `label`, but the file held plain strings, and three machines no longer matched their interaction: `primitive.box`, `curve.interpolateCurve`, `surface.extrudeCrv`). `🐍️fix-machine-labels.py` mirrors `buildSpatialStatelyMachineViewForSpec` (states, edges, mermaid) and takes every label from the authored interaction (or action for the 11 `selection.*` machines). No translation was invented: all 254 labels now carry the authored `{native,reuse}x{en,de}` matrix; 0 plain labels remain.
- JSON Schema `title` stays a plain identifier (`CadSnapshotText` is a type name and draft-07 requires a string). The four text facet schemas (`📸️snapshot`, `🔺️diff`, `💡️inferences`, `🧬️mutations` under `🚪️io/📝️text`) got a root `x-semio-ui` with `label` and `description` in `{en,de}` (the convention the mutation schemas already use for their properties), e.g. "CAD-Snapshot-Text" and "Die Textdarstellung von CadSnapshot: ...".

## 3. `command.*` without JSON definition

Added `spatial.action` assets in `📐️spatial.shape/🎬️actions`, same capability-stub shape as `command.addPoint` (`kernel.call spatial.action.capability`, the behaviour stays in `✏️editor/⚙️engine/🕹️interaction/🦀️.rs` and `🎬️actions/🏃️action-execution/🟦️.ts`):
- `🧭️assignDirectionFromPoint.json` (`command.assignDirectionFromPoint`, "Richtung aus Punkt zuweisen")
- `📶️assignExtrusionDistance.json` (`command.assignExtrusionDistance`, "Extrusionsabstand zuweisen")

## 4. Duplicate ids

- Attributes: the global lookup `loadAttributeDefinition(id)` (and `dedupeDefinitionCatalog`) silently dropped the second definition. All 10 attribute ids are now namespaced with their owning model definition: `aec.building.{material,opening}`, `aec.building.structure.{material,opening,uvalue,gvalue,bondable,exposure}`, `aec.building.energy.{uvalue,gvalue}`. References updated: the energy `from_geometry` transformation (`opening.fields`), the Rust typology unit test, two TS core-vec tests.
- Transformations: not a collision. Transformation ids are scoped by the owning model definition and looked up by the qualified id (`qualifiedTransformationId` = `<modelDefinitionId>.<id>`), so the four files resolve to `aec.building.structure.classic.from_aec.building.structure`, `...fem.line...`, `...fem.surface...`, `...fem.solid...`. No code references the bare id, so the ids and folder names are kept (renaming would only churn the path-projection fixtures and the taxonomy).

## 5. Ids used as interaction and action

Intended, no rename. `spatial.interaction` and `spatial.action` are distinct schema kinds with separate catalogs and kind-qualified references (`mutation: "interaction.call"` vs `mutation: "action"`, typology `interactions` vs `actions`). For the nine ids (`curve.line`, `curve.polyline`, `entity.createAnchor`, `transform.{copy,mirror,move,rotate,scale1d,scale3d}`) the action is the headless capability twin of the interactive tool; the `spatial.shape.curve.line` typology already lists `curve.line` in both lists.

## 6. Unlisted actions and interactions

Listing is consumed by typologies, and typologies drive viewer visibility toggles, entity-kind maps and the native construct-kit check, so only assets that produce a typed object were wired.

- New `spatial.shape` typologies (folder under `🗂️typologies`, embedded in `✏️editor/🗂️catalog/📐️shape/🦀️.rs`): `spatial.shape.entity.anchor`, `spatial.shape.measure.{area,distance,volume}` (anchor kind, matching the `entity`/`measure` special case in `buildTypologyToEntityKindMapForModelDefinition`), `spatial.shape.solid.boolean-{union,intersection,difference}`, `spatial.shape.feature.{extrude-wire,offset-surface}`.
- New `aec.building.concrete` typologies `building.wall` and `building.mushroomcolumn` listing the 8 concrete construct actions plus a commit action each (`building.wall.placeConcreteWallFrom2PointsAndHeight`, `building.mushroomcolumn.placeMushroomColumnFrom2PointsAndHeight`, capability stubs) and a place interaction each (`building.wall.placeConcreteWall`, `building.mushroomcolumn.placeMushroomColumn`, copied from `building.building.placeWall` with its own ids and en/de labels). The registry test requires every non-construct-kit typology to list at least one action and one interaction. The manifest kinds are now `action, interaction, typology`, both are embedded in `✏️editor/🗂️catalog/🏛️structure/🦀️.rs`, and two native commit cases were appended to `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json`. The Rust unit test that required the concrete definition to have no typologies now expects these two.
- The `spatial.shape.solid.boolean-*` typologies list `command.addSelection` and `command.finish` (the commands their interactions invoke); `measure.distance` also lists the new `measure.vertexDistance` action and `measure.volume` the new `measure.volume` interaction another agent added.
- Shared `command.*` actions are listed on the `spatial.shape` typologies whose interaction invokes them (precedent: `command.finish`), but not on the construct-kit typologies of the other definitions, whose action list must stay exactly the three mode actions.
- Left unlisted on purpose (tool or helper assets resolved by id, not object types): `transform.*` (6+6), `edit.*` (6 interactions), `selection.*` (13 actions), `command.constrainMoveCursor`, and the helper interactions `curve.construct`, `surface.construct`. A typology for them would add bogus visibility toggles. Nothing was deleted: every one is referenced by id.

Result: unlisted actions 37 -> 20 (selection 13, transform 6, constrainMoveCursor), interactions 22 -> 14 (transform 6, edit 6, two helpers).

## Validation

- `🐍️verify-asset-fixes.py`: 620 JSON files parse, 10 unique attribute ids, 10 unique qualified transformation ids, 49 typologies each with at least one action and one interaction (all referenced assets exist), every `command.*` referenced by an interaction is defined, 49 of 49 typology folders embedded in the Rust catalogs, every `include_str!` path exists, 0 plain machine labels. Unlisted: 20 actions, 14 interactions (the intentionally unlisted tool assets above).
- `🐍️audit-refs.py` on the dev root: 127 refs, 2 remaining hits, both documented false positives.
- `repo test-file` cannot run the CAD dev vitest suites: they are in-source suites (`import.meta.vitest`) and the rule table answers "imports none and is owned by nobody" for the entry files and for the three files whose paths were fixed, so the four path fixes were verified by resolving each target on disk, and the TS registry test only statically (its typology and action existence invariants are encoded in the verify script).
- `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-cad-cad` could not reach the CAD crate: after about 40 minutes in the capacity queue and a 244-crate build, it failed in `semio-framework-pack-json` (`🧰️framework/🔨️modules/🎒️pack/🔤️json`: unresolved `semio_framework_pack_json_core` and moved `Json*` items), an unrelated in-flight framework refactor by another agent; an earlier attempt failed on a duplicate Cargo workspace member (`🛰️sidecar/🚦️ready`). The Rust-side changes (typology unit test expectations, catalog embeddings, new interaction/typology assets) are therefore verified only statically (paths resolve, JSON parses, ids match); rerun the command once the framework builds.
- Still to run by whoever owns the TS suites: the CAD vitest project (registry test, core-vec, spatial-kernel-semio, interaction-commits fixture).
