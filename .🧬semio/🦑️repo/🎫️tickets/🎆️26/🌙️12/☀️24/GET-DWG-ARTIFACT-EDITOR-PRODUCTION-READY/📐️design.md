# 📐️ DWG editor: design and module contract

Root: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any` (AC below). AC1018 re-exports AC and must keep compiling.
Baseline (2026-12-24): static SVG image; inserts, dimensions, true colours, linetypes, lineweights, layer state never drawn; splines drawn as control polygon; one unknown object makes the whole file fail to open; the only drawing mutation replaces the entire drawing.

## Ownership (one writer per folder)
| Lane | Owns | Delivers |
|---|---|---|
| codec | AC/🚪️io, AC/🧬️schema/📸️snapshot/📦️objects, AC/🧬️schema/📸️snapshot/📄️document, AC/🧬️schema/🧮️geometry, AC/🔮️oracles | every real file opens and saves; new entity types |
| scene | new AC/🎬️scene (crate `semio-s-artifact-stdio-dwg-scene`), AC/🧬️schema/📸️snapshot/✏️drawing/🖼️preview | drawing to displayable items, picking, snapping |
| edits | AC/🧬️schema/🧬️mutations, AC/🧬️schema/🔺️diff, new AC/🧭️edits (crate `semio-s-artifact-stdio-dwg-edits`), AC/🧬️schema/📸️snapshot/✏️drawing/🦀️.rs | granular mutation, CAD operations |
| editor | AC/✏️editor, AC/👁️viewer, AC18 editor/viewer/examples | canvas, tools, panels, shortcuts, EN/DE |
| release | playground variant, launch entry, site packaging | dev server, static site |

## Shared contract
- `DwgLogicalObject.handle` is the identity of everything selectable. Selection ids are decimal handles.
- Plane coordinates are world XY, y up. The canvas is y down: only the editor's window flips.
- `scene`: `DwgScene::build(&DwgLogicalDrawing, &DwgHeaderVariables, DwgSpace) -> DwgScene`, `DwgScene::update(&mut self, drawing, changed: &[u64])` (only changed handles and their dependents), `items() -> &[DwgSceneItem]`, `pick([f64;2], tolerance) -> Option<u64>`, `region([f64;4], crossing: bool) -> Vec<u64>`, `snap([f64;2], tolerance, DwgSnapKinds, from: Option<[f64;2]>) -> Option<DwgSnap>`, `grips(handle) -> Vec<DwgGrip>`, `bounds()`, `bounds_of(&[u64])`.
  `DwgSpace::{Model, Layout(u64)}`. `DwgSceneItem { handle, layer_handle, color: [f64;4], width: f64, dashes, segments: Vec<DwgSegment>, fill: Option<..>, texts: Vec<DwgSceneText> }`; `DwgSegment::{Move, Line, Cubic, Close}`.
- `edits`: pure functions `fn(&DwgLogicalDrawing, &DwgHeaderVariables, args) -> Result<DwgEdit, DwgEditFault>`; `DwgEdit { mutations: Vec<DwgMutation>, selection: Vec<u64> }`. Faults have EN and DE messages.
- Mutation: one granular kind carrying objects put and handles removed (plus the layer list when it changes), with a sparse diff and exact inverse. A move of one line must cost one object, never the drawing.
- `layers` is a view of the layer records; every edit keeps list, records and controls consistent.

## Rules
Concise code, no comments inside definitions, docstrings start with an emoji. Test first; every feature gets a language-neutral fixture and a third-party oracle where one exists (LibreDWG, ezdxf). No git writes. No new runtime dependencies. EN and DE labels. This Mac has 16 GB RAM: one cargo process per lane at a time, always through `repo`, never kill processes you did not start. Work reports go in this ticket folder.

## Compiling (all lanes, from 19:05 on 2026-12-24)
Do not start `repo cargo` or bare cargo. Use `native-cargo.sh <cargo args>` in this folder: one shared target folder, one run at a time, admitted by the memory guard. A plain unadmitted cargo is cancelled by the guard. Always pass `--locked` unless you own the lock change, `--message-format short`, and one or two `-p`. Write code while someone else compiles; read the newest result in the scratchpad file `native.log` first.

Slot: from about 19:50 to 20:05 the raster sessions stop compiling for 45 minutes. Have your code complete and reviewed by then. Order: scene, edits, write, then editor. Keep exactly one queued run per lane; a run that is refused may be started again.
