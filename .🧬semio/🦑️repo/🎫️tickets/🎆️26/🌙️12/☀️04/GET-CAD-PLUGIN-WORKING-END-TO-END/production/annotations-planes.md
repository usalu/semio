# 🗒️ Persistent annotations and construction planes

Status: written and read through, **nothing compiled, nothing run in Rust or TypeScript**. Only Python ran: both new oracles, the replay of the 11 new mutation vectors with the Python reference, and a JSON parse of fixtures and schemas.

## Design

### Document
- `CadSnapshot` / `CadArtifact` / `CadDiff` gain `annotations` and `constructionPlanes`. Both are omitted from JSON while empty, so existing committed fixtures stay as they are.
- `CadAnnotation { id, modelDefinitionId, kind: linear|aligned|angular|radial|note, anchors, offset, axis, text }`.
- `CadAnnotationAnchor { objectId, fraction, point }`: a point inside an object's own box is stored as a fraction of that box, so it follows move, turn, scale and resize. A free point stays put.
- `CadConstructionPlane { id, label, origin, xAxis, yAxis }`. The world planes (`world.xy|xz|yz`) are built in, not stored.
- Mutations (binary tags 21 to 25): `create-annotation`, `replace-annotation`, `delete-annotation`, `create-construction-plane`, `delete-construction-plane`. Renaming a plane is delete plus create at the same index. Undo comes from each mutation's inverse.

### Tools (8 new interaction assets)
`annotate.linear|aligned|angular|radial|note`, `measure.angle` (Enter accepts, K keeps it as a dimension), `plane.threePoints`, `plane.fromFace`. `measure.distance` also got K to keep the value. Typed keys: `dl da dg dr tx ag pl pf`.

### Active plane
- Stored per window (`CadWorldWindowConfig.activePlaneId`). A plane made by a tool becomes active.
- The engine works in the plane's frame: scene, snap index, grid and pointer points go in; previews and commit outcomes come back (`work_plane`, `preview_frame`). On the ground plane nothing is transformed.
- The viewport gets `engagementPlane` in the selection lane, so the existing host intersects the pointer ray with the plane.
- Typed coordinates are therefore plane coordinates.

### UI
- Viewport: persisted annotations in the annotation layer (the selected one in the primary tone), witness segments for linear dimensions, a marker at the origin of a non-ground plane.
- Artifact panel: sections for annotations and planes, with select and delete. Inspection: text, offset and delete for an annotation; name, origin and delete for a plane.
- Window HUD, while no tool runs: one button per plane, the active one pressed. This is the only place to switch planes.
- English and German texts for all of it.

## Files (under `…/✳️any`)
- New engine modules in `✏️editor/⚙️engine/🕹️interaction/`: `🗒️annotations`, `🧭️work-plane`, `🧭️preview-frame`.
- New: `✏️editor/🎭️modes/✏️edit/🗒️annotations`, `✏️editor/🎮️commands/🗒️annotation`, five folders under `🧬️schema/🧬️mutations/`, eight assets under `…/📐️spatial.shape/🕹️interactions/`.
- Tests: `🧪️tests/🗒️annotations` and `🧭️work-plane` with fixtures and Python oracles (under the interaction engine), `🧬️mutations/🧪️tests/🔬️annotation-vectors`, 11 mutation vectors, 10 cases in the interaction-commits fixture, catalog counts +8.
- Edited: schema (Rust, JSON, proto, GraphQL, TS), text grammar, binary protocol, SQLite (Rust, SQL), hubs diagnostics, demo asset, oracle catalog, mutate-cad-1 (py, rs, feature), kit, step, terminology, commands, command registration (five places), window config, panels, mode view, commit, refusal, measure and scene engine files, shape-edits catalog, `🎮️commands` `Cargo.toml` (new dependency on the documents mutation crate, so `Cargo.lock` changes).

## Untested, open or limited
- Compile. The riskiest places are the record derives on the nested `CadAnnotation` and the text form of its mutations (nested lists on one line).
- Other agents edited the same files throughout (layers, result preview, drag and release). Their code already uses `plane` in the engagement commands; the seams need a compile.
- Annotations cannot be picked in the viewport: the framework annotation layer has no hit testing. Select them in the artifact panel.
- Radial dimensions take two picks (centre, rim); picking a circle does not set them.
- The gumball and the viewport grid drawing ignore the construction plane. No "look at plane" camera command.
- TypeScript: the SQLite projection does not handle the two new lists and refuses a snapshot that carries them; the window config parser refuses `activePlaneId`. The TS engine was not updated for the new tools.
- Oracles are independent standard-library Python, not a third-party library (numpy and scipy are not installed).
- `📚️examples/⚙️machine/🔣️.json` was not regenerated.
- The plane buttons appear in every idle window HUD; tests that expect no HUD options there will need updating.
- `📏️length.json` was rewritten with different JSON formatting.

## Second round: the listed limits (this section supersedes "Untested, open or limited" above)

Still nothing compiled. Run: the two annotation/plane oracles; **three.js** (third party, `🧪️tests/🧮️annotation-oracle`, run through a plain-node copy, not through `bun test`) agrees on dimension values, anchor following and plane frames; `check-module-paths.py` 754 files, 0 absent; all JSON under the subset parses. numpy and OpenCASCADE are not installed.

### Done
- **Viewport, both renderers.** Each shown annotation has a handle (an axis-carrying marker, the framework handle drag). A click selects, a drag moves the dimension line offset or the note text (live preview), release writes one `replace-annotation`, Escape cancels. A selected note has X/Y/Z handles. Delete/Backspace and the context menu delete the selection. No handles while a tool runs.
  - Framework change: handle drag gained an opt-in `activate` moment for a click without travel (Rust handle-drag, wgpu arm, host, interpreter; React session and types). Nodes that do not bind it behave as before.
- **Active plane.** Gumball via `gumballFrame` (both renderers already read it). Grid: on a non-ground plane the host grid is switched off (`lod_json`) and a 20 m, 1 m grid is drawn on the plane as preview segments, in the preview colour.
- **Activation** from the artifact panel (world planes and named planes) and the palette (`setConstructionPlane` with a plane choice incl. `next`, `mod+alt+p`).
- **Layers.** Annotations and planes carry `layer`, assigned in the inspection panel. Hidden: not drawn, not exported, plane left out of the switchers. Locked: no handles, no delete. Colour: shown in panel rows and used by export.
- **Export.** The drawing route (DXF/SVG) writes one drawing layer per shown annotation (lines, value or text, layer colour), seen from above. Other targets keep the loss notice.
- **TypeScript.** SQLite projection handles layers, annotations, anchors and planes (new test and fixture; table count 7 → 11); window config parser accepts `activePlaneId`.

### Open
- **Crate size:** `interaction-commits` is 290,173 and `editor` 291,237 bytes against 262,144. My two modules add about 22.5 kB to `interaction-commits`; it needs a split either way.
- **Viewport colour:** the annotation lane only knows theme tones, so a layer colour is not painted in the viewport.
- An angle dimension can be selected but not moved (its arc has a fixed screen radius). No "look at plane" camera command.
- Export is a top view; dimensions in vertical planes collapse. That stdio writes drawing text into DXF and SVG was assumed, not checked.
- The panel's plane actions rely on the panel dispatch carrying the focused CAD window; otherwise the command answers with an error.
- New dependencies (`Cargo.lock` changes): modes → `semio-ui-contract`, io → `interaction-commits`.
- `every_command` in the dispatch fixture got my six commands; retained-jobs and publication-lane fixtures were not extended.
- Drag preview is process memory in the guest, not document or window state.
