# Scene cache (owner: scene-cache, 2026-12-22)

## Live (BIM, compiles against the current framework)

- **Plan**: the layers lane is the static drawing only. Selection, hover and gesture marks travel in the canvas overlay lane
  (`overlay_layers_json`); `LayerKey` no longer holds selection or hover, so neither rebuilds or re-pages the layer.
- **Section**: same split. An overlay above 64 KiB is folded into the paged drawing (`OVERLAY_LANE_BYTES`).
  The section drawing now honours options and worksets as the plan does.
- **3D instances** carry no `selected`/`hovered` flag (hosts paint both from the selection lane), so hover and selection leave the
  instances lane unchanged. Editor and viewer.
- **Hide and isolate**: `hidden_elements` in the plan, section and world window configs, `isolated_elements` added to plan and section.
  Rule and count: `kit::Shown::of(snapshot, hidden, isolated).element(id)` / `.hidden_count()`; openings, wall sweeps and hosted
  railings follow their host; ids the model lacks are ignored. Applied to plan, section and 3D drawing (incl. structural overlay).
  Window config publication bound raised from 4 KiB to 64 KiB so the lists fit.
- **Config schemas** (JSON, GraphQL, proto, TS) of the three windows brought up to the Rust records (they also lacked
  `selectedOptions`, `worksetVisibility`, and for 3D `sectionBox`, `structuralOverlay`).

## Mesh cache and engagement (live too, after host-input and mesh-resources)

`scene-cache-1222.patch` is **already written into the live tree; do not apply it**.

- **Per-solid mesh cache**, one per app instance (`world::MeshCache` in `GestureOwner`): one `Arc<str>` and content key per solid.
  Same committed revision: no comparison. New revision: a fingerprint of colours, vertices, normals, triangles; only changed
  solids are serialised. The paged meshes lane holds `{"id","content"}` only, so mesh text is held once. Without window
  resources the mesh data stays inline and nothing is cached.
- **Overlays** (structural, energy envelope): cached with their markers and heatmap, keyed by revision and the window's
  configuration without camera, projection and section plane; at most 4 sets of the current revision.
- Energy envelope surfaces honour hide and isolate.
- Hover, selection, camera and preview still rebuild the scene record (instances, selection, camera, preview), no mesh text.
- **Engagement**: while `utilities::draws(utility)`, `world3d_selection_json_engaged(.., drag: true)`; under select,
  `world3d_selection_json_engaged_on_selection`. Plane: floor of the storey the window draws on.
- `BimConfig` holds only tool options, which change no committed drawing, so it is in no scene or mesh key.

## Most likely not to compile

1. `E/…/🧊️world/🦀️.rs`: `MeshCache::{overlays,named,text}` borrows; `let (Some(DslValue::String(id)), Some(data)) = …` let-else.
2. Same file: `framed_scene`'s `'a` lifetime (solids borrow the inference only).
3. `G/🦀️.rs` `world_pages`: the build closure that swaps the cache out of the owner and back.
4. `E/🧰️kit/🦀️.rs` `Shown::of`: the closure with the named lifetime.
5. World window and envelope unit tests: the closure capturing the cache mutably; `element_solids.get_mut`.
6. Editor unit test: new arities of `SceneKey::of`, `world_pages`, `pages_over`, `render_over_with_resources`.

## 3D drawing: what the host reads

Only the World3dScene selection JSON (React `parseSelection(scene.selectionJson)`, wgpu scene-bridge). `WindowEngagement.session_active`
drives the command bar and HUD only. The scene now sets it.
While a tool is armed: left button draws; **Alt + right drag orbits**, right drag (plain or Shift) pans, wheel zooms (React bindings;
wgpu not checked).

## Tests

- Run: `scene-cache-config.test.ts` (this folder) with `repo tools exec --light bun`: 1 pass, 6 expectations.
- New or changed Rust tests, **not compiled or run**: plan, section, world window units; hide/isolate fixture
  `🗃️hidden-elements.json`; render world unit; editor unit; `🧵️gestures/🧪️tests/🧷️app` (marks now in the overlay lane).

## Unverified and open

- No Rust compiled or run.
- Picking and box selection over linework do not yet filter hidden elements (with the tools owner).
- Select engagement in 3D: that the select gesture moves an element from `worldPointerDown` to `worldPointerUp` is not checked (gestures owner).
- The effect on the 0.3 s and the 325 MB peak is not measured. wgpu orbit bindings not checked.

## Editor and viewer (2026-12-22, not compiled)

Shared by both:
- `render::world`: mesh data, content-keyed `SolidCache`, instances without selection flags.
- `render::plan`: linework layers, `highlight`, `hover_marks`, crop clipping.
- `render`: the hide and isolate rule (`Shown`).
- Window resource pages; inference on demand per body.

Viewer, added now:
- World: one `SolidCache` per instance, meshes named by content key.
- Plan: drawing cached per window (revision, storey, hidden, isolated); selection and hover in the overlay lane.
- `hideElements`, `isolateElements`, `showAllElements` and the two lists in both window configs.
- Narrow refresh: one body per window command, both bodies on selection.

Still separate, on purpose:
- Editor only: utilities and gestures, previews and engagement flags, structural and envelope overlays, phases, design options and worksets, markers, section and sheet windows.
- Viewer visibility is by storey toggle plus the element lists. H, J and Shift+J work as in the editor; a window that hides something shows "{count} hidden" and a show-all control.
