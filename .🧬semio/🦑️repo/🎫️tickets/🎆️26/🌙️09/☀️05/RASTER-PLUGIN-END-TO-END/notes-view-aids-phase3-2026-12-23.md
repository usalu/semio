# Rulers, guides, grid, snapping (phase 3)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `P` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

## Confirmed by running

Bun only. No Rust was compiled or run.

- `P/📏️rulers/🧪️tests/🟦️.ts`: 3 pass (snap, ruler and drag fixture, d3 as oracle).
- `🖌️Paint2dHost/📏️view-aids/🧪️tests/🟦️.tsx`: 3 pass (server render, command arguments).
- `X/✏️editor/🎮️commands/🧭️view-aids/🧪️tests/🟦️.ts`: 2 pass (Ajv, fast-json-patch).
- `X/✏️editor/🎚️config/🧪️tests/🔬️unit/🟦️.ts`: 22 pass.
- Not run in a browser: the app needs a wasm build.

## Lines the coordinator must add (build and tests need them)

`X/✏️editor/🔁️action-bridge/🦀️.rs`, in `command_from_action`:

```rust
        "setViewAid" => RasterCommand::SetViewAid(decode(action, patch_args(args, &[]))?),
        "addGuide" => RasterCommand::AddGuide(decode(action, number_input(action, args)?)?),
        "moveGuide" => RasterCommand::MoveGuide(decode(action, number_input(action, args)?)?),
        "removeGuide" => RasterCommand::RemoveGuide(decode(action, plain())?),
        "clearGuides" => RasterCommand::ClearGuides(decode(action, plain())?),
```

`X/✏️editor/🔌️app-assembly/🦀️.rs`, after the `RASTER_VIEW_COMMANDS` fold (the dependency is already in the editor `Cargo.toml`):

```rust
    let builder = semio_s_artifact_raster_raster_editor_view_aids::RASTER_VIEW_AID_COMMANDS.iter().fold(builder, |builder, (id, name, text, category)| {
        let kind = if *category == "view" { ActionKind::View } else { ActionKind::Mutation };
        builder.command(raster_internal_command(id, LocalizedLabel::native(name[0], name[1]), category, kind)).action_describe(*id, LocalizedLabel::native(text[0], text[1])).action_interactive_job(*id, InteractiveJobClassification::Migrated)
    });
```

`X/✏️editor/🖥️app/🦀️.rs`, tool id array: `"setViewAid", "addGuide", "moveGuide", "removeGuide", "clearGuides",`

The editor root crate was 260,497 of 262,144 bytes. The lines above add about 1.2 KB; measure again after them.

`X/✏️editor/🗣️terminology/🦀️.rs`:

```rust
        view_aids: native_en "View", native_de "Ansicht", reuse_en "View", reuse_de "Ansicht";
        rulers: native_en "Rulers", native_de "Lineale", reuse_en "Rulers", reuse_de "Lineale";
        grid: native_en "Grid", native_de "Raster", reuse_en "Grid", reuse_de "Raster";
        grid_spacing: native_en "Grid spacing", native_de "Rasterabstand", reuse_en "Grid spacing", reuse_de "Rasterabstand";
        show_guides: native_en "Guides", native_de "Hilfslinien", reuse_en "Guides", reuse_de "Hilfslinien";
        snapping: native_en "Snapping", native_de "Einrasten", reuse_en "Snapping", reuse_de "Einrasten";
        add_horizontal_guide: native_en "Add horizontal guide at", native_de "Horizontale Hilfslinie anlegen bei", reuse_en "Add horizontal guide at", reuse_de "Horizontale Hilfslinie anlegen bei";
        add_vertical_guide: native_en "Add vertical guide at", native_de "Vertikale Hilfslinie anlegen bei", reuse_en "Add vertical guide at", reuse_de "Vertikale Hilfslinie anlegen bei";
        horizontal_guide: native_en "Horizontal guide", native_de "Horizontale Hilfslinie", reuse_en "Horizontal guide", reuse_de "Horizontale Hilfslinie";
        vertical_guide: native_en "Vertical guide", native_de "Vertikale Hilfslinie", reuse_en "Vertical guide", reuse_de "Vertikale Hilfslinie";
        remove_guide: native_en "Remove guide", native_de "Hilfslinie entfernen", reuse_en "Remove guide", reuse_de "Hilfslinie entfernen";
        clear_guides: native_en "Clear guides", native_de "Hilfslinien löschen", reuse_en "Clear guides", reuse_de "Hilfslinien löschen";
```

`X/✏️editor/📌️panels/🔍️inspection/🦀️.rs`: next to `mod operations;`

```rust
#[path = "🧭️view-aids/🦀️.rs"]
mod view_aids;
```

and before `tree.build()` in `render`:

```rust
    let view_rows = view_aids::render(document, runtime, labels)?;
    tree = tree.section(format!("{ROOT}.view"), Some(ui_label(labels.view_aids.as_str())?), false, semio_plugin::ui_node_list(view_rows.into_iter().map(Ok))?)?;
```

`X/✏️editor/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs` (held by `raster-phase3-shortcuts`):

- `every_command()`: add `SetViewAid { field: "grid".into(), value: "toggle".into() }`, `AddGuide { axis: "vertical".into(), value: 4.0 }`, `MoveGuide { index: 0, value: 8.0 }`, `RemoveGuide { index: 0 }`, `ClearGuides {}`.
- keyword match: `SetViewAid => "view-aid"`, `AddGuide => "add-guide"`, `MoveGuide => "move-guide"`, `RemoveGuide => "remove-guide"`, `ClearGuides => "clear-guides"`.
- `artifact_lane`: add `"addGuide", "moveGuide", "removeGuide", "clearGuides"`.
- Raise the four pinned counts by 5.

## To compile and run

- `X`'s workspace has its own `Cargo.lock`; the new member `semio-s-artifact-raster-raster-editor-view-aids` needs a lock update.
- Crates: the new one (tests `🎮️commands/🧭️view-aids/🧪️tests/🔬️unit`), editor session (config tests), commands, editor, panels, surface paint (`P/🧪️tests/🔬️unit/🧲️view-aids`), UI scene plane, engine board (wgpu host).

## Changed

New:

- `P/🧲️snapping/{🦀️.rs,🟦️.ts}`, `P/📏️rulers/{🦀️.rs,🟦️.ts,🧪️tests/🟦️.ts}`, `P/🧭️view-aids/🦀️.rs`, `P/🧪️tests/{🧫️fixtures/🧲️view-aids/🔣️.json,🔬️unit/🧲️view-aids/🦀️.rs}`.
- `🖌️Paint2dHost/📏️view-aids/{🟦️.tsx,🧪️tests/🟦️.tsx}`.
- `X/✏️editor/🎮️commands/🧭️view-aids/` (crate), `X/✏️editor/🎚️config/🧭️view-aids/🧬️schema/🔣️.json`, `X/✏️editor/📌️panels/🔍️inspection/🧭️view-aids/🦀️.rs` (not mounted yet).

Edited:

- `P`: `🦀️.rs` (modules), `🖥️raster-host/🦀️.rs` (state, document sync, drawing), `🧹️host-retirement/🦀️.rs`.
- `Paint2dViewAids` carrier: `🎨️paint2d-scene/🦀️.rs`, `🖼️plane/🦀️.rs`, UI scene `📦️packages/🦀️rust/🦀️.rs`, os `🔌️plugin/🦀️.rs`, scene `📄️documents/🟦️.ts`, four test fixtures with a full initializer.
- Hosts: `⚙️EngineCanvas/.../🖌️paint2d/🦀️.rs` (ruler and guide pointer, publish), `.../🖌️paint-editor-and-composite/🦀️.rs` (settings), `🖌️Paint2dHost/🟦️.tsx` (observed camera, overlay, `snap` for `TransformOverlay`).
- Config: struct, diff, `set-view-aids`, preparation, initialization, five schema leaves, two tests.
- `X/🚪️io/🎞️scene-projection/🦀️.rs` (`canvas`, `guides`), `X/✏️editor/🧰️scene-helpers/🦀️.rs`.
- Registry: raster `Cargo.toml`, `📋️build-owners.json`, commands `🦀️.rs` and `Cargo.toml`, editor `Cargo.toml`, `🔭️view/📇️contracts/🦀️.rs`, `📢️fault-notices/🦀️.rs`.

## Behaviour

- A drag out of a ruler creates a guide; a drag back onto the same ruler removes it. Existing guides are grabbed only with the layer tool.
- Keyboard: Enter on a ruler adds a guide at the view centre; arrows (Shift: 10 px) and Delete on a focused guide (React). Numeric entry is the inspector section.
- Snapping: nearest line within 8 screen px of guides, canvas edges and centre, layer edges, grid. Gestures use `RasterHost::snapper(ids).snap` (wgpu) and `useViewSnap` (React).
- View settings are session config; the default shows rulers and guides, hides the grid, and snaps.
