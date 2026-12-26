# 📰️ Visual styles of the 3D view (row 25), package C, 25 December 2026

All writes are in `~/.frz/ccy-pC`, on top of package B's U-stair change. **Written, not compiled and no test run** (only a node script for one fixture and `rustfmt` parsing).

## What a user gets

- Styles Wireframe, Hidden line, Shaded (default) and Realistic (material colours without edges, sun shadows), with EN and DE labels.
- Editor 3D window: a select in the window options, the command `setVisualStyle` (Alt+1 steps to the next style), the window's context menu, the view properties field and the view template row.
- A window following a 3D view writes the style to that view (shared, undoable); otherwise to its own window config. A template that states a style locks it, with a message.
- Viewer 3D window: the same select, command and Alt+1, window config only.
- Realistic shows sun shadows when the window's sun study is on; it does not switch the study on. Materials have no textures or roughness.

## Where (under `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/`)

- Schema: `VisualStyle`; `View.visual_style` (3D kinds only, refused elsewhere) and `ViewTemplate.visual_style`; template resolution; `set-view`, `set-view-template` and their patches; graphql, JSON, proto and TS mirrors; SQLite SQL, rows, census and TS; world window config and its four mirrors.
- Mapping to the hosts: `painted` in `🖌️render/🧊️world`; both fields `shading` and `showEdges` are always sent.
- Wiring: `view-graphics` command, args bridge, manifest, command table, choices, chrome, play-app menu, properties, terminology, fault notice `bim.graphics.style-template`, viewer.
- Framework: `world3d_selection_json_painted`, shading word `hiddenLine` (React and wgpu), `MeshData::feature_edges` so the wgpu host draws element edges too.

## Tests added

- Style mapping and cycling against `🖌️render/🧊️world/🧪️tests/🧫️fixtures/🕶️visual-styles.json`.
- Command law (window vs view, next style, template lock) in `✏️editor/🧪️tests/🎛️choices`.
- Viewer command rows, key and context-menu expectations, refresh-scope row, fault-notice list.
- Feature edges against three's `EdgesGeometry` (Rust and TS); `hiddenLine` row in the shared shading fixture.
- Which edges are *visible* is decided by the GPU depth buffer; no CPU law states it.

## To check after compiling

- `📏️cells/🦀️.rs`: the `View` census list did not follow the field order of `View` (colour fill, area scheme and legend are declared before phase, scale and detail). I reordered it to the declaration order; run the SQLite tests to confirm.
- `view-graphics` `set_view_template` passes a raw value for the assigned `template` field; I wrapped `visual_style` in `Assigned` in the new command, but the template row's `set` path passes it raw like `scale` and `detail`.
- wgpu host tests that expect inline meshes without edges (camera fit uses 1.0 instead of 1.001 for them), world shader tests, golden SQLite or schema fixtures.
- The look of hidden line and wireframe in both hosts. GLB surfaces are not repainted in hidden line.

**Walk camera:** not small (first-person controller, eye height and collision, keys and touch in both hosts). Not done; its own package.

## Reading against `ccy-p-baseB` (second reader, nothing compiled or run)

Two defects fixed in `ccy-pC`, both in `✏️editor/🎮️commands/🎨️view-graphics/🦀️.rs`:

1. `SetVisualStyle` pushed `world::config::addressed(..)` without `?`; it returns a `Result`, so the package did not compile.
2. Assigned fields were written as raw values. `Assigned<T>` is read as `{ "value": .. }`, so a view template's visual style could not be set from the command or the properties panel. The same line also broke scale, detail, phase and the view range, and "apply template" (these were already so in the base). A new `assigned` helper wraps them; an empty value now clears the field. No test was added; the "to check" note on the raw value above is settled by this.

Checked without finding a defect: struct literals of `View`, `ViewTemplate`, both world window configs, `WorldView` and `SceneInstanceMaterial3d`; the schema mirrors; SQLite column order (entity list, SQL and TS agree) and the census order (follows the struct); patch write, restore and minimal, so undo of `setVisualStyle` on a view restores it (a window-only style is window config and is not in undo); EN and DE labels; key, menu, options and palette reachability; wgpu and React hidden line.

Notes, not changed:
- React hidden line takes the theme background colour; wgpu takes an explicit environment background first.
- wgpu now derives feature edges for every inline mesh without edges, in all apps that use the 3D world, not only BIM.
- Python fixtures, Rust and TS tests and the viewer and editor test expectations were not read.

The assigned-field fix, with line style colour added, is also its own patch against the base, `pkg-T-ccy-1225.patch`, with the test `view_template_fields_and_assignment_are_written_and_cleared` (not run). `ccy-pC` holds the same source lines and the same test, so diff package C against base plus that patch.
