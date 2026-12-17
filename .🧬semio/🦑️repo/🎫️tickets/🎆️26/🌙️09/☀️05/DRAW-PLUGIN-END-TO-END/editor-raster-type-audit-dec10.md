# Editor Raster Composition Type Audit

Read-only comparison of current live callers and staged raster schema/projection/window/authentication and native host patches. The 86-file composition was parsed elsewhere, but no complete typed build was run here. Source may change in the shared worktree; recheck exact patch bytes before applying.

## Definite blockers

The staged projection changes `with_visual` from a three-argument closure to five arguments (`editor-raster-source-projection.patch:349`). The staged window patch updates Editor canvas and Viewer fallbacks, but leaves the production vector export caller `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs:229` at `|prepared, _, fresh|`. It must accept the extra lane and artboard arguments or the Editor crate fails typechecking. A search of ticket patches found no vector:out correction.

The mounted scene native tests at `🧬️schema/🎬️scene/🧵️mounted/🧪️tests/🔬️unit/🦀️.rs:148,163–170,174,186–200,249` also use the old three-argument closures. They must be updated for the five-argument interface. The Editor selection tests at `✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs:101,104,108` call the old canvas render signature ending in Locale; the staged window render now requires raster lane, mounted artboard and a ViewModel. Supply a fixture ViewModel and explicit absent owners or adapt the test harness.

## Cross-checks and limits

The guarded borrowed page patch updates the four existing framework helper calls in `🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs:175,183,191,193`, while the window patch updates the Viewer call; a current workspace search found no other callers. The native host patch updates the only `render_canvas_scene_node` caller found and no external `CanvasImageFieldJson` struct literal was found in the renderer search. This is a source census, not proof of type correctness, trait compatibility or lifetime correctness.

The previously noted `document-tree-reconcile` full Canvas2d literal is now included in the staged schema patch; do not treat that earlier warning as current. Retained typed Big UI catalog omission remains a separate typed-read schema issue documented in `canvas-pack-wire-audit-dec10.md`.

After fixing call sites, use the repository managed full type/build route against an exact guarded composition, covering production Editor, Viewer, mounted scene tests, framework window tests and native WGPU. Parse-only and independent stub metadata probes cannot establish the borrow and retirement interfaces of this combined composition.
