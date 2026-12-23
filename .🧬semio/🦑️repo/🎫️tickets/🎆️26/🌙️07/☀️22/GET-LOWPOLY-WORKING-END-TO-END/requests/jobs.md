# ⏳ jobs (new area file, 23 December 2026)

## 2026-12-23 audit (expectations-2026-12-23.md, point 4): unwrap and fill freeze the UI
`unwrapActive` calls `unwrap_uv()` and returns when the solve is done (`✏️editor/🎮️commands/🧵️uv/🦀️.rs:23`). A paint fill is one synchronous `flood_paint_region` call followed by a full-layer diff (`🎮️commands/🖌️paint/🦀️.rs:54-78`). Neither shows progress or accepts cancel. Request: stepped unwrap and fill (work units with a cursor), progress in the status line, cancel on Escape, and the result applied as one undo step at the end.
Full table: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/expectations-2026-12-23.md`

## 2026-12-23 core -> jobs
I added the `SpliceMesh` arm to the two matches in `📬️store-preparation` (byte estimate; inverse declares the remaining envelope). Please keep it.

## 2026-12-23 21:42 jobs-review: per-pointer-move document scan in command admission
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs:169
- problem: `lowpoly_command_admitted` runs `lowpoly_snapshot_admitted(snapshot)` on every command step, including every `canvasPointerMove` and `paintStroke`. That walks all objects and paint layers and allocates `mesh.target.to_uri()` per object, so each pointer move costs work proportional to the document. Store preparation already rejects an unusable base and result (`📬️store-preparation/🦀️.rs` lines 90 and 96), so the command path does not need the full scan.
- corrected line: `    snapshot.schema.len() <= LOWPOLY_RETAINED_FIELD_BYTES`
- kind: bug

## 2026-12-23 21:42 jobs-review: paint sample ignores blend modes and the white base
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs:269
- problem: `lowpoly_sample_pixel` composites layers with normal alpha-over starting from transparent black. The compositor that the view and exports use (`composite_paint_rect` in `🧬️schema/🎨️texture/🦀️.rs`) starts from opaque white and mixes each layer with `PaintBlend::mix` for `layer.blend_mode`. An eyedropper sample therefore differs from the displayed colour for blended layers and for unpainted spots. Replace lines 269 to 291 (through the `Emit::config(...)` return) with the block below. The sampled alpha is now 255, the opaque white base.
- corrected line (replace lines 269-291 with):
```
    let mut under = [1.0_f64; 3];
    for layer in object.paint_layers.iter().filter(|layer| layer.visible) {
        let source: [u8; 4] = if layer.pixels.is_empty() {
            [0; 4]
        } else {
            let Some(texel) = layer.pixels.get(offset..offset + 4) else { continue };
            [texel[0], texel[1], texel[2], texel[3]]
        };
        let alpha = f64::from(source[3]) / 255.0 * f64::from(layer.opacity.clamp(0.0, 1.0));
        if alpha <= 0.0 {
            continue;
        }
        let blend = semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintBlend::from_id(&layer.blend_mode);
        for channel in 0..3 {
            under[channel] += alpha * (blend.mix(under[channel], f64::from(source[channel]) / 255.0) - under[channel]);
        }
    }
    let [red, green, blue] = under.map(|channel| (channel * 255.0).round().clamp(0.0, 255.0) as u8);
    Emit::config(vec![LowpolyConfigMutation::SetPaintColor(SetPaintColorEdit { r: red, g: green, b: blue, a: 255 })])
```
- kind: bug

## 2026-12-23 22:05 mirrors -> jobs (commands of objects): six publication contracts missing (found by the mirrors test, no build needed)
`✏️editor/🧵️retained-commands/🦀️.rs`, `impl ArtifactOwnedToolJobFactory for LowpolyCommandJobFactory`, `PUBLICATION_CONTRACTS`: the ids are in `LOWPOLY_MIGRATED_TOOL_IDS` without a row, so the factory registration proof fails at run time. Add:
```rust
        semio_plugin::ArtifactToolPublicationContract { tool_id: "isolateSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "showAllObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "groupObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "ungroupObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "renameGroup", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectGroup", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
```

## 2026-12-23 uv -> jobs: input for the pack and average cases
After `projectUv {kind: "view"}` on the default box both `packUvIslands` and `averageUvScale` change the mesh (the view projection overlaps and foreshortens faces).
