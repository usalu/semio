# Lowpoly registered example sweep

The editor's current `LowpolyPlayApp::examples` returns five deferred scene sources plus the Forest source; the artifact declaration builds the same list. The blank option is supplied separately by `empty_example_birth`, not by one of those six. The example selectors resolve the named source through the framework's `catalogue_example_document` and the deferred producer. `demo-session` is an authored command fixture, not a seventh source returned by this editor roster; the generated source inventory's example-folder names are not the runtime picker list.

| Id | English / German | Objects | Authored input |
|---|---|---:|---|
| tree | Tree / Baum | 4 | `📚️examples/🌳️tree/🖼️assets/🎬️scene.json` |
| house | House / Haus | 5 | `📚️examples/🏠️house/🖼️assets/🎬️scene.json` |
| car | Car / Auto | 6 | `📚️examples/🚗️car/🖼️assets/🎬️scene.json` |
| character | Character / Figur | 7 | `📚️examples/🤖️character/🖼️assets/🎬️scene.json` |
| crate | Painted Crates / Bemalte Kisten | 2 | `📚️examples/📦️crate/🖼️assets/🎬️scene.json` |
| hexagonal-cut-concrete-forest-left | Hexagonal Cut Concrete Forest Left / Sechseckig geschnittener Betonwald links | 1 | managed producer from `📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🧊️.mesh.json` |

Paths in the table are relative to `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`. The scene JSON and corresponding leaf metadata exist and match the gallery Rust table's English/German labels and ids. A bounded read-only input check found supported box/frustum kinds, finite declared transforms, valid authored colors, and no external image/model/URL references in any of the five scenes. Their procedural textures are created from inline colors/patterns.

All five deferred functions call `📚️examples/🧱️gallery/🦀️.rs::document`, then the scene owner `🚪️io/🎬️scene/🦀️.rs::snapshot_from_scene`. That owner constructs every retained object with `mesh_state: Some(state)` and its matching `managed_mesh_child_handle`; the produced snapshot is printed and handed to the framework's document loader. The Forest path and its separate stale standalone DSL are documented in concrete-forest-current.md. These are source conclusions, not evidence that the current release has successfully opened every example.

The neutral TypeScript gallery test checks id/locale metadata and nonempty scenes for all five. The authored native gallery test calls the real scene producer, verifies painted objects, and checks DSL print/parse equality for all five. The editor catalogue test separately resolves House by id and checks a nonempty snapshot; corresponding id-dispatch/owned-state assertions for Tree, Car, Character and Crates are absent. The native tests were not run in this read-only sweep. A conditional failure in the current gallery producer is silently mapped to `LowpolySnapshot::default()` by `unwrap_or_default()`; no such failure was demonstrated for the present inputs.

Existing older-cut English browser result files report passes for Tree, Car, Character and Crates in `🗑️generated/journeys/en/results.json`; House failed there but passed the later `feature-witnesses/en/results.json` rerun. Those cases check a changed nonempty scene and screenshot, not exact authored objects or mesh state. They do not prove the current release. The current Forest journey was strengthened after the earlier report: it now compares every source vertex id/position, face id and UV corner in the render transfer, then tests selection. No recorded Forest result was found. No new browser, compiler or tests were started by this sweep.

## Catalogue dispatch coverage

The existing editor native test now table-drives Tree, House, Car, Character and Crates through `EditorApp::<LowpolyPlayApp>::catalogue_example_document(id)`, parses each returned DSL, checks its exact count (4, 5, 6, 7, 2), and verifies every mesh state and its matching managed child handle. It independently parses the checked-in authored scene JSON with `serde_json` and checks its object count against the same table. `gallery::SCENES` embeds those authored scene files using `include_str!`; no previously generated fixture is required. The blank-document assertion remains.

Nightly rustc parse-only `-Z unpretty=ast-tree` passed in run 20261227T094614096Z-47003-4vr2kq. This is syntax validation only; the Rust test has not been compiled, linked or executed. The attempted stable rustfmt parse was unavailable because that toolchain has no rustfmt component (20261227T094548076Z-44910-yk9jqr). No compiler build was started.
