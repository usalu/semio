# 🔀️ Importer/exporter mesh: target and rules

## What a cell means
A cell is one artifact × one format × one direction. A cell is **done** only when all five hold:
1. **Leaf**: a real implementation under `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/<format>` or `🚪️io/📤️export/🧵️serializers/🗿️artifacts/<format>`. It composes the `🗄️stdio` artifact of that format; it never reimplements the format.
2. **Declared**: listed in `import_stdio_kinds()` / `export_stdio_kinds()` and in the derived composition.
3. **Reachable**: a user can pick it (file open, drop, save/export choice) in the editor, with English and German labels.
4. **Tested**: a language-neutral fixture, a round-trip test, and an independent third-party oracle that reads our export (or writes our import input).
5. **Faithful**: anything the format cannot hold is reported to the user as a diagnostic, never dropped silently.

A cell that makes no sense is `n/a` with a one-line reason. `n/a` is a decision, not a way to skip work.

## Target per family (I = import, E = export)
| Family | Artifacts | Target |
|---|---|---|
| Solid 3D | cad, process3d, generation3d | step IE, gltf/glb IE, obj IE, stl IE, ply IE, dwg IE, dxf IE, json IE, png E |
| Mesh 3D | lowpoly, remodeling, gisterrain | gltf/glb IE, obj IE, stl IE, ply IE, las IE, dwg IE, dxf IE, json IE, png E |
| Assembly 3D | puzzle 3d/5d, block 3d/5d, wfc 3d/grid3d, fem 3d, shooting | gltf/glb E (I where geometry becomes a part), obj E, stl E, ply E, json IE, png E |
| 2D | drawing, layout, note, puzzle 2d, block 2d, generation2d, gismap, wfc 2d/grid2d, fem 2d | svg IE, dxf IE, dwg IE, pdf IE, png E, json IE |
| Raster | raster, wfc bitmap | png, jpg, gif, bmp, tiff IE, svg E, pdf E |
| Document | writer, playbook, note, equation, procedure | md IE, docx IE, html IE, pdf E (I where text is recoverable), txt IE; equation also MathML (xml) IE and LaTeX (txt) IE |
| Presentation | presentation, sequence | pptx IE, pdf IE, png E, md IE |
| Table | program, forms, vcs, curation, sequence, all norm artifacts | csv IE, tsv IE, xlsx IE, json IE; norm also docx/pdf report E |
| Building | bim model, energy model | ifc IE, bcf IE, gltf E, dxf/dwg E, xlsx E, csv E; energy idf/epjson/epw IE |
| Graph | flow, dag, wires, jack, rewriting | json IE, txt IE, GraphML (xml) IE, csv edge list E, svg/pdf/png E |
| GIS | gismap, gisterrain | GeoJSON IE, plus their 2D / mesh rows |
| Container | home, space, playground | zip IE, json IE |
| Hub | every stdio `🧿️semio` subset | every stdio format of that subset, IE (value: csv tsv xlsx xml json html; document: md docx html pdf txt; presentation: pptx pdf) |

## Working rules for every package
- One shared worktree. No branches, no worktrees, no git command that changes the repository. Claim files with `repo claim add` before editing.
- Use `repo` for every build and test. Never start cargo, nx or bazel directly. This machine has 16 GB: one cargo build per package at a time, wrapped as `repo capacity run --memory=1500 -- repo cargo …`.
- Put every script and report in this ticket under `packages/<package>/`; generated output under `packages/<package>/🗑️generated/`, deleted at the end.
- Third-party libraries only as test oracles.
- Report a cell as done only with the command and result that shows it. Report failing and untested cells as such.

## Shooting (agreed 2026-12-23, 22:12)
- SVG and PNG exist only as host export commands (`✏️editor/🎮️commands/🖨️export`), not as declared artifact formats. GLB is import only, as an asset.
- Not built by its session: DXF, DWG, PDF, glTF, OBJ, STL. These are ours.
- Do not edit the plugin until session local_75090a12-6fe3-48b0-93f8-baf8f6d78839 says its live check passed.
- That session also uses `fleet-turns.py`: keep its path stable.

## Lock refresh, pass 3 (still to report)
puzzle 3d/5d/root, block, playbook, procedure, note, gismap, wfc bitmap; cad and graphs have reported nothing yet.

## Results and open points (2026-12-23, 22:20)
- First mesh check (declared and connected only, no conversions): 40 of 61 artifacts pass, 21 fail. Norms pass through one shared leaf folder; `mesh-matrix.py` does not know `sharedLeaves` yet and undercounts by 150 cells.
- `repo stage lock --stale` stopped at the first unresolvable workspace and staged nothing. Changed in `🎭️stage-run/🔒️lock/🟦️.ts` with a test (test result pending): failures among merely stale workspaces are named, the other locks are staged.
- Integration: `📋️build-owners.json` still names `semio-s-artifact-puzzle-2d-pdf-export` and the removed generation2d pdf export crate. Find its generator, do not edit by hand.
- Lock pass 3 includes everything reported until 22:19. Still to come: block, gismap, flow, dag, trinity.

## Focus from 2026-12-24, 04:10 (weekly usage at 85%)
- Only io-stdio-docs and io-stdio-geometry submit tests; the other twelve sessions are paused through `packages/paused-sessions.txt` (delete a line to resume a session, then message it).
- State: about 721 of 738 cells written and connected (571 by `mesh-matrix.py` plus 150 norm cells through shared leaves); proven by tests: vcs csv/xlsx/tsv, semio drawing import. Open: gismap (g1-m07 rewrites it), shooting (its session goes first), note.
- Order after that: semio-plugin framework check, then one artifact at a time. Prefer local builds here once the Shooting component is built.
