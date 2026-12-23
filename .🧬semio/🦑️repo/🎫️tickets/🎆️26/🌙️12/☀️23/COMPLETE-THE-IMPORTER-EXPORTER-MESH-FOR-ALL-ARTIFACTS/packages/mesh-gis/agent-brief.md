# 🧭️ mesh-gis: brief for the per-artifact writers

Read `CLAUDE.md`, `../brief.md` and `../../plan.md` first. Repo root: /Users/ueli/Documents/semio. You work in the one shared worktree: no git commands that change anything, no worktrees. Others edit this tree: never revert or overwrite what you did not write. Write files only inside your scope (given in your prompt).

## Reference shape
lowpoly: `✏️s/🔌️plugins/💠️lowpoly/…/🚪️io/🔀️exchange/🦀️.rs` (format picked by extension/id, one exported file, ZIP for companions) and `…/✏️editor/🎮️commands/📤️media/🦀️.rs` (`RequestFileOpen` → `importMeshFile {name,payload,mode}` → mutations in one edit; `exportMesh {format}` → `DownloadMediaExport`). Also see how lowpoly's manifest, toolbar/menu, drop handling, fault kinds and localized (en, de) notices wire these.

## Shared codecs
`🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io`: `decode_mesh(bytes, SemioMeshFormat::{Stl,Obj,Ply,Gltf,Las,Dwg})` (📥️import crate, feature `dwg`) and `encode_mesh(mesh, …Png too)` (📤️export crate, features `dwg`,`png`). Never reimplement a format; never edit 🗄️stdio. DXF mesh does not exist there yet: the coordinator of mesh-gis adds `SemioMeshFormat::Dxf` separately; leave DXF out and keep the format table easy to extend (one row per format).

## Requirements per cell
leaf (composes stdio) → listed in import/export_stdio_kinds + derived composition + schema metadata → reachable in editor (open/drop, format choice, en+de labels) → tested (language-neutral fixture, round trip, third-party oracle as dev-dependency: gltf, tobj, stl_io, ply-rs, las, dxf …) → faithful (a user-visible diagnostic for what the format cannot hold). Changes to documents go through mutations (event sourced), never direct state writes. No comments inside definitions; docstrings start with a fitting unique emoji.

## Building
`repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib` from the repo root, one at a time, in the background if long. Queueing is normal. 16 GB machine shared with many sessions. If a dependency crate outside your scope does not compile, record the error and keep going.

## Report
Append your rows to `packages/mesh-gis/cells-<artifact>.md`: cell, state (done/gap/n/a+reason), evidence (test name, command, result), and what was not run. Do not claim a test passes unless you saw it pass.
