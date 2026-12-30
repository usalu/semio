# 🧩️ Raster features A, 2026-12-27

**State: one patch, uncompiled, live source not edited.** No cargo or bun run. Changed `.rs` files parse with `rustfmt`, JSON parses, the patch applies with `-F0` to copies of its bases. The canvas fixture was checked against `gl-matrix` with a node replica of the TS test (5 cases, 0 mismatches); the TS test itself was not run.

- Patch: `features-a-2026-12-27.patch` (48 files). Shadow: `~/raster-features-a/{base,new}`.
- Overlap with `port-rust`: only `🧬️schema/📢️fault-notices/🦀️.rs`; its base here is the port-rust result, so **land port-rust first**.
- Overlap with `port-ui` (`~/raster-port-ui`): none.

## Landing

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END" && patch -p1 --no-backup-if-mismatch < "$T/port-rust-2026-12-27.patch" && patch -p1 --no-backup-if-mismatch < "$T/features-a-2026-12-27.patch"
```

`E` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `S` = its parent.

## Audit corrections (confirmed in source)

| # | Audit claim | Source says |
|---|---|---|
| 2 | Clipboard shortcuts missing | Present. The framework's `clipboard_command_definitions` binds mod+x/c/v; `E/🔌️app-assembly/🧪️tests/shortcuts.json` (`framework`) already asserts it. Nothing changed. |
| 3 | Eyedropper has no command | Present end to end. `Paint2dHost` maps `sampleColor` to the eyedropper and dispatches `setBrushColor` / `setMaskValue`; the wgpu host does the same for pointer and keyboard. It samples the selected layer only. Nothing changed. |
| 4 | SVG import only needs wiring | Wrong. The deserializer needs the native rasterizer, which the wasm guest lacks (`S/🚪️io/🦀️.rs` says so). Adding the kind would offer files that always fail. Needs a host-side rasterizing step or a guest rasterizer. **Not done.** |
| 7 | `magicErase`, `selectOpaquePixels` registered but unreachable | Wrong. Neither is in `RasterCommand`; the files are unmounted. `erase-similar` is not a `RasterMutation` variant, and the files use `alpha_locked` and `magic_contiguous`, which the live model lacks. |
| 12 | No history panel, no snapshots | The framework history panel exists for every app, with checkpoints (`commitCheckpoint` takes a message), alternatives and revert-to-command. See below. |

## 1. Silent fallbacks: done

- `apply_filter::operation` returns `Option`; `filtered_pixels` refuses an unknown name (`unknown_filter`, `mutation.invariant`); pixel-compute refuses too. This also stops an effect filter with bad parameters from becoming Sharpen.
- `create_layer_of_kind` returns `Result<_, UnknownLayerKind>`; `addLayer` / `dropLayerKind` fault `raster.layer.kind-unknown` (en, de notice). Test call sites updated.
- Tests: the two new refusal laws (adjustment-params tests with `🌳️layer-tree-helpers/🧪️tests/🧫️fixtures`, apply-filter tests), fault-notice laws.

## 6. Canvas rotate and flip: done

- New `transformCanvas {operation}` (`E/🎮️commands/🔄️transform-canvas`), five operations. It emits only existing mutations (layer transform, unlinked mask, guides, canvas), so it is one edit with existing inverses and no resampling. Refused when any layer is locked.
- Registered in the command table (appended last), bridge, app assembly, geometry factory and proof; five rows in the canvas size section of the inspector, en and de.
- Tests: `transform_canvas` table test (Rust, TS with gl-matrix), geometry command laws (round trip with inverses added), wire-and-action-bridge laws (counts 96 to 97).

## 7. Magic eraser and opaque selection: half done

- **Opaque pixels: done** as `selectPixels` method `opaque` (pixel alpha, or mask coverage), with an inspector row (en, de). It combines with the current selection by the merge mode. The orphan `🫥️select-opaque-pixels` command stays unmounted; delete it or its coverage crate in a later cleanup.
- **Magic eraser: not done.** It needs a new mutation variant through about 20 files (binary borrowed and original codecs, text codec and grammar, proto, graphql, JSON, TS, targets, pixel compute, command tables, gesture hosts). The wiring is written, uncompiled, in `second-wave-mount-live.patch`, mixed with alpha lock and other features. Port it from there as its own change. `magic_contiguous` now exists for it.

## 9. Wand global mode: done; sample all layers: not done

- New session setting `magicContiguous` (default on), a toggle on the wand's tool options, and `setPaintTool` accepts it. Off: the wand runs the colour-range path over the whole layer.
- Config schemas updated (JSON x2, graphql, proto field 8, TS). If `🌱️initialization` or preparation fixtures pin encoded config bytes, they need regenerating after the first run.
- Sample all layers needs the selection job to composite the document into the layer's pixel grid. **Not done.** The new toggle and opaque method have no dedicated mounted `selectPixels` test yet.
- Tests: `select_pixels` tests, set-paint-tool tests, config unit tests, inspection selection panel tests (fixture row added).

## 12. History and snapshots: not changed

Remaining real gap: the panel lists commands and alternatives but **no list of named checkpoints**, and its Commit button sends no name. Fixing it means adding checkpoints to the framework `HistoryView` and `ui_history_panel`, shared by every app; it should be its own framework change.

## Run after landing

Through `repo`: raster model, mutation, io and editor tests; geometry command tests; `transform-canvas/🧪️tests/🟦️.ts`; config and shortcuts TS tests. Then in a browser: rotate and flip a layered document with a linked and an unlinked mask and guides, undo; wand with Contiguous off; Select Opaque Pixels.
