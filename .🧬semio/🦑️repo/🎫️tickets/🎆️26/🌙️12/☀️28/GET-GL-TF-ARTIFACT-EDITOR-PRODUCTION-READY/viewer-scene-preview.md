# Viewer scene preview audit

The Viewer has an assembly seam for choosing a scene but its viewport always uses the document default (or scene zero if the default is absent or invalid). A multi-scene document therefore cannot preview another scene without changing the artifact default. This is a source audit, not a browser reproduction.

Evidence under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`:

- `🚪️io/🎬️scene-assembly/🦀️.rs:247-251` exposes `assemble(snapshot, scene: Option<usize>)`; its `None` path chooses the valid document default, otherwise scene zero.
- `👁️viewer/🧩️surface/🗃️cache/🦀️.rs:63-65` always passes `None`, and caches by revision only. The viewport consumes that assembly in `👁️viewer/🧩️surface/🪟️viewport/🦀️.rs:216-218`.
- The outliner lists scenes in `👁️viewer/🧩️surface/🌲️panels/🦀️.rs:104-143`, but selected rows are filtered to node IDs. View configuration has no scene field (`👁️viewer/🧩️surface/🎚️config/🦀️.rs:11`), and the view option action enumerates shading, lighting, tone mapping, projection, exposure, grid and material variant, not scene (`👁️viewer/🧩️surface/👓️view/🦀️.rs:40-60`). The editor default-scene action is an artifact mutation, not a Viewer preview selection (`✏️editor/📌️panels/🔍️inspection/🦀️.rs:490-492`).

A clean seam is a local per-view, document-scoped optional scene selection, exposed as a View control labeled Scene / Szene with Document default / Standard des Dokuments plus named scene choices. Pass the validated selection to `assemble`; include it in the assembly cache key. Keep it independent of the artifact and its revision; clear or revalidate it on document replacement and scene deletion. Reconcile camera, framing and selection when the scene changes.

Neutral regression: a valid glTF fixture with two scenes, each containing a distinct root and mesh, with scene 0 as default. In Viewer, choose scene 1 and assert the resulting assembly and visible viewport contain only scene 1 roots; choose document default and assert scene 0 returns. Verify artifact bytes/revision and exported default scene stay unchanged. Cover an absent or invalid selection, document replacement and cache separation, and compare fixture interpretation with an independent glTF library. The current Demo has one scene, so it cannot establish this behavior.


## Implementation review

The new viewport resolves a valid Viewer scene and supplies it to both assembly and lanes caches; each key includes the scene. The preview action validates `scene-N`, scopes the selection by document ID, resets camera and increments frame epoch. Initial fitting therefore uses the chosen assembly bounds rather than the previous opened-frame record. The outliner explicitly binds each multi-scene Viewer row to `gltfSetViewOption` with its row ID as the scene value, and provides a default-scene action. Actual browser tree dispatch remains unverified without a browser run. No missing cache call-site signature was found in the glTF subset; no compile was run.

A concrete remaining frame issue: `👓️view/🦀️.rs:182-190` computes Frame Selection and view-preset bounds from selected nodes, or all document nodes if none are selected, without considering the previewed scene. After switching scene, F or a preset can frame the off-scene geometry or an old selection rather than the visible scene. Compute bounds from the active scene assembly and restrict selection to its visible nodes, with a two-scene fixture whose meshes are widely separated.

The Pages smoke (`pages-smoke.ts:469-477`) checks alternate-scene camera availability and projection, returns to default, and compares exported bytes after returning to Editor. This is stronger than testing the label alone, but it does not assert mesh geometry or scene framing; add observable distinct geometry/bounds and the F/preset case. Its `.first()` text locator may target an unintended duplicate: prefer the outliner tree item scoped by role/name once its rendered accessibility contract is verified. Source inspection cannot establish that the tree renderer dispatches this bound action on click.

## Implemented and checked

The Viewer scene rows preview their own scene and show the current scene. The localized default action clears the override. The choice lives in the existing local per-document configuration, with reuse of its bounded document records. New content replacing a document clears that document's preview record. The Editor keeps displaying the authored default. Both scene caches include the visible scene. The view and preset framing commands use the visible scene and disregard selection outside it.

The neutral native regression covers local state and unchanged default, both cache scopes, and refusal of a nonexistent scene. A second neutral two-scene model checks framing in both roles with an off-scene selection. Khronos accepted the framing model and Three.js independently found both authored centers. Rust syntax checks passed for the view, config, cache, widget, bridge and Editor call sites. The Pages browser journey now switches role, switches the scene from its row, checks the visible cameras and viewport, clears the override and checks a byte-identical GLB after returning to the Editor. Native and full-browser execution still await a fresh artifact.
