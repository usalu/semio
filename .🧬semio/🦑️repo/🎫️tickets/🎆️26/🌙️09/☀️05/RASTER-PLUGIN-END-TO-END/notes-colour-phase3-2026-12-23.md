
## kernel (healing brush)

`A` = `🧰️framework/🔨️modules/🔲️pixels/🎛️adjust`. `Retouch::Heal { offset }` is in the kernel and its TypeScript twin.

Law: healed = source pixel + mean of (destination - source) over a box of radius `clamp(size / 16, 2, 64)` pixels (the brush diameter), weighted by destination alpha × source alpha, from original pixels only; alpha and blending as the clone stamp. Integer arithmetic. Pairs whose source lies outside the image are left out; a pixel whose own source lies outside is not changed.

### Changed
- `A/🩹️heal/🦀️.rs` (new): `heal_radius`, `brush_reach`, running-sum tone (`Tone`).
- `A/🖌️retouch/🦀️.rs`, `A/🦀️.rs`, `A/🟦️.ts`.
- `A/🧬️schema/{🦀️.rs,🟦️.ts,🔣️.json,🔗️.graphql,🛰️.proto}`.
- `A/🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`: heal stroke, `heal` case (selection, region undo).
- `P/📦️packages/🟦️typescript/🎛️adjust/🟦️.ts` (new), `.../package.json` (`./adjust`), `P/🧪️testing/🧭️ownership/🔣️.json` (strict and test roots).

### Needed from the materialize slice (the workspace does not compile until this is done)
`P/🪄️materialize` matches `Retouch` exhaustively and builds `BrushWindow`:
- `🌿️value/🦀️.rs`, `retouch_bytes`: arm `Retouch::Heal { offset }` with its own tag (for example `out.push(4); signed(out, &offset);`).
- `🌿️value/🦀️.rs`, intent check: `Retouch::Clone { offset } | Retouch::Heal { offset }` for the offset limit.
- `⚙️job/🦀️.rs`, `render`: `BrushWindow.pixels` must be the input samples of `brush_reach(retouch, stroke.size, (input.width, input.height), tile)` (equal to `tile` except for heal), and `source` for clone and heal `cloned(cache, input, reach, offset)`. `BrushWindow` has no new field; `rect` and `selection` stay the tile's. For heal read `pixels` with `read(cache, input, reach)`, not `writer.current`. The tiles read (cache pins, witness) must include the reach.
- `🧪️tests/🦀️.rs` (:762, :868) and `🧪️tests/🔮️oracle/🟦️.ts` (:176): same arm and reach. `🧬️schema/*` if it lists retouch kinds.

TypeScript: `BrushJob` takes `pixels`/`source` for `brushReach(retouch, size, image, rect)`.

### Tests
- `bun test A/🧪️tests/🟦️.ts`: 26 pass, 0 fail (sharp: constant offset heals exactly; flat destination within 1 of `convolve` mean; stats).
- `tsc --strict` on the package entry and the test: no output.
- Materialize TypeScript test: 3 pass.
- Ownership test: 10 pass, 1 fail: `default task preserves exact neutral compiler and runtime argv` stops with "Original parent Script process invocation required" in `P/📜️script.ts:14`, before it reads the roots.
- TypeScript timing, 2048x2048 diagonal stroke: 32 px brush 196 ms (longest 16k-pixel step 9.6 ms), 128 px 154 ms.

### Not verified
Rust never compiled or run (`semio-framework-pixels-adjust`, including `a_heal_respects_the_selection_and_its_region_undoes_it`).

## framework (compositor effect content, materialize heal, threshold/posterize through the kernel)

Paths are relative to `🧰️framework/🔨️modules/🔲️pixels`.

### Changed
- Compositor: `CompositeContent::Effect(Effect)` and `RasterStackContent::Effect(Effect)` with TypeScript twins (`kind: "effect"`); tiles cull/equality; a moved carry with noise or gradient recomposites everything; schema leaves in `🧩️compositing`, `🗂️layers`, `🔲️tiles`; `Effect` type exported from the TS package entry.
- Materialize: `Effect` and `Retouch` intents were already there; added the `Heal { offset }` arms, identity tag 4, fixture entry, oracle and schema text.
- `✍️editing`: `Threshold`/`Posterize` run the adjust `Kernel`. Threshold now refuses fractional amounts (Rust, TS, schema).
- Adjust crate (not my slice, small): `RetireOwned` derives on `Effect`, `GradientStop`, `Kernel` and its private parts, `artifact_retire_leaf!(Channel, Distribution, Shape)`, `Kernel::positional`, TS `effectWriter`, dependency `semio-framework-value`.
- New dependencies: pixels → pixels-adjust; compositing test companion → pixels-adjust (dev). `Cargo.lock` needs the build to update it.
- Outside pixels: match arms in `🗺️surface/🎨️paint/🧩️compositing/🦀️.rs`. The raster plugin only constructs these enums, no edit.
- New fixture `🧩️compositing/🧪️tests/🎛️effect-content/🔣️.json`, read by the compositor and layers tests in both languages.

### TypeScript tests run (bun 1.4.2), all passing
compositing, layers, tiles (66 tests); then editing, adjust, materialize, retirement, frames (122 tests); editing again after the fractional-threshold case (72 tests).

### Not verified
- No Rust was compiled or run.
- Position-dependent effects use canvas coordinates, so a noise pattern moves when the stack bounds change.
- Kernel/Effect clone allocations are not charged to the retained-work ledger.
- `tsc` typecheck was not run.

### Needed from another slice
- Raster plugin: `applyFilter` amount for threshold must now be a whole number; its filter-options and apply-filter schemas still say `number`.

## layers (all eight adjustment kinds as non-destructive layers)

X = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. Nothing Rust was compiled.

### Commands for the inspector and pickers
- Add: `addLayer {kind}` (also `dropLayerKind`), kind = `adjustment` (brightness/contrast) | `levels` | `curves` | `hueSaturation` | `colorBalance` | `threshold` | `posterize` | `noise`.
- Change a parameter: `patchLayer {layerId, field, value}` or `patchLayers {layerIds, field, value}`; `field` = parameter name, `value` = JSON text (bare text is a string: `red`; lists: `[[0,0],[128,160],[255,255]]`; `null` removes the stored value).
- Change the kind: same commands, `field="adjustmentKind"`, `value` = one of the eight kinds (`brightnessContrast`, not `adjustment`).
- Names and ranges: brightness, contrast (-1..1); channel (rgb|red|green|blue), inputBlack 0..254, inputWhite 1..255 (> inputBlack), gamma 10..999, outputBlack, outputWhite 0..255; points (2..16 pairs, inputs increasing); hue -180..180, saturation, lightness -100..100; shadows, midtones, highlights (3 × -100..100), preserveLuminosity; level 0..255; levels 2..256; seed, amount 0..255, distribution (uniform|gaussian), monochrome.
- A change that makes the whole effect invalid is refused, so move `inputBlack`/`inputWhite` without crossing.

### Changed
- `X/🧬️schema/🎛️adjustment-params` (new, Rust and TypeScript): kind list, names, identity defaults, `effect_from_params`, `brightness_contrast_from_lookup`, `validate_adjustment`; re-exports `Effect` and `Kernel`.
- `change-layer-adjustment-parameter`: values are `RasterAdjustmentValue` (number, string, boolean, list), whole-effect validation.
- `change-layer-adjustment-kind`: writes a row for every parameter of both kinds; new optional `params` payload field (`null` = leave absent), which makes the inverse one mutation that restores kind and values. Text, binary, grammar, JSON, GraphQL, proto and Python reference follow.
- Both apply paths (cold diff and the retained candidate in `🔨️modules/🏠️host/🧰️owned/🧩️mutation-candidate`), `composite-and-media` and `prepare` (`RasterStackContent::Effect`), `patch-layer`, `addLayer` kind options (EN/DE), fault notices (two obsolete ones removed), `📦️packages` Cargo dependency `semio-framework-pixels-adjust`.
- Fixtures: `X/🧬️schema/🎛️adjustment-params/🧪️tests` (fixture, Rust test mounted in the mutations companion crate, TypeScript test), updated kind-change vector and parameter tests, new retained kind-change test in the binary mutation unit tests.

### TypeScript tests run (bun 1.4.2)
All `bun:test` files under `X/🧬️schema`, `X/🚪️io`, `X/🧪️tests`: see the final count in the report; the one failure is the fault-notice classification of identifiers from other slices (`raster-camera-requires-retained-work`, `raster.gradient.invalid`, `raster.retouch.pixels-only`, `raster.retouch.invalid`).

### Not verified
- No Rust compile or test. The Python mutation reference was only parsed, not run. No UI run.

### Needed from another slice / coordinator
- Coordinator: `Cargo.lock` update (offline), then compile and test raster-model, diff, layer-props mutations, mutations + companion, io, editor, app assembly and the owned host crates. raster-model is close to the source admission limit (about 239 KB of 262 KB).
- Inspector (`📌️panels/🔍️inspection`) still shows only brightness/contrast controls; the catalogue panel only offers `adjustment`.

## mutations (filter effects, gradient fill, retouch strokes, pencil)

### Done
- `ApplyFilter.params` replaces `amount`; effects (levels, curves, hueSaturation, colorBalance, threshold, posterize, noise) run through `EffectJob`, limited by the selection. New mutations `gradient-fill` (tag 24, proto 25) and `retouch-stroke` (tag 25, proto 26). One kernel job for cold replay and the host pixel pipeline: `✳️any/🧬️schema/🧬️mutations/🖌️pixels/🧮️kernel-job/{🦀️.rs,🟦️.ts}`.
- Editor: config `filterParams`; commands `setFilterParameter` (replaces `setFilterAmount`), `paintGradient`, `retouchStroke`; `paintStroke` tool `pencil`; action bridge, app-assembly (en/de), publication contracts, app tool list.
- New crate `semio-s-artifact-raster-raster-editor-commands-paint` (`✏️editor/🎮️commands/🎨️paint-commands`): `commands-2` was at 32 files and `commands` above 262,144 bytes with the new code.
- Framework scene contract `Paint2dEditingOptions.filterKind` also admits levels, curves, hueSaturation, colorBalance, noise (Rust, TS, JSON, fixture).

### Command names and arguments for UI and hosts
| Action | Arguments |
|---|---|
| `applyFilter` | `layerId`, `filter`, `params` (object; may be omitted = `{}`; amount filters `{amount}`; `filter:"currentFilterConfiguration"` uses the session filter and parameters) |
| `setFilterKind` | `value` |
| `setFilterParameter` | `name`, `value` (numeric text becomes a number) |
| `paintGradient` | `layerId`, `shape` (`linear`\|`radial`), `startX`, `startY`, `endX`, `endY` (layer pixels), `dither` (bool). Colours, opacity, target, selection come from the session |
| `retouchStroke` | `layerId`, `kind` (`clone`\|`heal`\|`smudge`\|`dodge`\|`burn`), `offsetX`, `offsetY` (source offset of clone/heal, else 0), `range` (dodge/burn tonal range), `xs`, `ys` (layer pixels, at most 2048; round to 1/16 px so the raw arguments stay below 65,536 bytes). Size, hardness, strength (brush opacity) come from the session |
| `paintStroke` | as before; `tool` may be `pencil` |

Gesture handling for the later wave: `paintGradient` and `retouchStroke` are one dispatch on release (one undo step). Abort = do not dispatch. The clone/heal source point is host state; only the offset is sent. No tool ids or keybindings were added for gradient/retouch/pencil (they carry arguments).

### Deviations from the contract
- No `PaintStroke.hard` field: at hardness 1 the rasterizer already gives binary coverage, so `tool:"pencil"` writes a brush leaf with hardness 1. The pencil therefore needs no schema or codec change.
- `GradientFill` has a `target` field (`pixels`\|`mask`).

### Not done
- No live preview for gradient or retouch strokes (no streamed phases); only the committed edit, computed with the existing progress and cancel.
- No Rust fixture/leaf tests for `gradient-fill` and `retouch-stroke` beyond the kernel-job cases; no TS undo test (TS only checks that the job leaves its source untouched).
- The inspection panel lists no apply buttons or parameter inputs for the effect filters, and no effect labels.
- `.grammar.semio` rules for the two new mutations are unverified.

### TS tests run (Bun, all passing)
- apply-filter, editor config, kernel-job (6 tests, includes `sharp`): 30 pass, 0 fail together.
- transform-image: 2 pass.

### Not verified
Nothing Rust was compiled or run. `kernel-job/🧪️tests/🦀️.rs` expects bytes generated by the TS twin.

### Needed from others
- `repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path <raster Cargo.toml>` (new crate, new `pixels-adjust` dependency), also for `🌎️hub/Cargo.lock` if it pins the raster crates.
- `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` still names `setFilterAmount` (looks generated; regenerate).
- `raster-editor` crate is about 260 KB of 262,144 bytes and `raster-model` 3,901 of 4,000 lines: further code needs new crates.

## scene fields

Owner of the Rust side: rust-host. `Paint2dScene.editingOptions.paintTools` (Rust `Paint2dEditingOptions.paint_tools: Paint2dPaintTools`), omitted on the wire when it equals the default:

```json
{"gradientShape":"linear","gradientDither":false,"gradientStops":[{"at":0,"color":"#2878dcff"},{"at":65536,"color":"#ffffffff"}],"tonalRange":"midtones"}
```

- `gradientShape` `linear`|`radial`; `gradientStops` 2..16 entries, `at` 0..65536 ascending, `color` `#rrggbbaa`. The editor sends the resolved stops (custom stops, else foreground to background; grey levels when the mask is the target). Empty only in the default.
- `tonalRange` `shadows`|`midtones`|`highlights`|`all`, for dodge and burn.
- Size, hardness, opacity (= strength) are the existing `brushSize`, `brushHardness`, `brushOpacity`.
- Tool ids arrive in `activeUtility`: `paintPencil`, `paintGradient`, `retouchClone`, `retouchHeal`, `retouchSmudge`, `retouchDodge`, `retouchBurn`.
- The clone and heal source point is host-local, never in the scene and never dispatched; only `offsetX`, `offsetY` of `retouchStroke` carry it.

## panels

Paths are relative to `…/✳️any` of the raster artifact. No cargo run: none of the Rust below is compiled or tested.

**Done**
- New crate `raster-editor-controls` (`✏️editor/🎛️controls`): parameter ranges, component paths (`midtones.1`, `points.2.0`), curve point add/remove, resumable sampled histogram. Fixture `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/{🦀️.rs,🟦️.ts}`.
- New crate `raster-editor-draft-preview` (`✏️editor/🫧️draft-preview`): runs the apply-filter leaf on the session filter draft.
- Inspector: `📌️panels/🔍️inspection/🎛️parameters` (number, select, toggle, balance, curve point controls for every adjustment kind and effect filter; histogram sparkline). New sections `raster-inspector.adjustment` and `raster-inspector.filter` (each has its own 32-row budget). A filter draft shows only the filter section, with Apply and Cancel.
- Commands: `patchLayer`/`patchLayers` and `setFilterParameter` accept component paths; `setFilterParameter {name:"", value:null}` drops the draft; `setFilterKind` sets initial params. `config` has `initial_filter_params`, `filter_draft_active`.
- Catalogue offers all adjustment kinds; EN+DE labels in `🗣️terminology`; `escape` drops the filter draft.
- `🖥️app`: composite previews the filter draft when there is no stroke preview; operation progress (with cancel) also heads the properties panel.
- Test expectations updated: inspection `operations.json` (no `amount`), `🔣️.json` (operations section 23 → 21), selection test (apply dispatches `currentFilterConfiguration`), fault-notices `notFault` (catalogue row ids).

**TS runs (Bun 1.4.2)**: controls 3/0 (includes `sharp`), shortcuts 2/0, inspection colors 1/0. fault-notices 5 pass / 2 FAIL: unclassified identifiers in camera, gradient, retouch, paint-tool and tool-option sources and `mutation.apply.*`, plus declared `raster.view-aid.invalid` with no source. None comes from this slice's files.

**Not done or limited**
- No draggable curve: `🖱️ui` has no generic plot or draggable element; dragging would need pointer dispatch on a scene surface (later wave). Curves are edited by numbers only.
- Histogram is a Unicode block sparkline, computed synchronously inside the panel render (stride-sampled, at most 2^18 pixels); not a background job and shows no progress.
- No canvas preview of uncommitted adjustment-layer edits (number fields keep their own draft until commit).
- Filter preview only up to 2^19 pixels, synchronous, not visible-tiles-first; larger images show a notice.
- `documentNodes` budget (128) not measured for a pixel layer with mask, many groups and a many-parameter filter.
- `📋️build-owners.json` not updated for the two new crates.
- I edited `📌️panels/🔍️inspection` without claiming it.

**Needed**: offline lock update of the raster workspace (two new members), then build and test `raster-editor-controls`, `-session`, `-commands`, `-commands-2`, `-panels`, `-draft-preview`, `raster-editor`. `raster-editor` source is now about 259.7 KB of 262,144.
My size measurement (mounted non-test sources) puts `raster-editor-commands` at about 284.6 KB, above the 262,144 limit; this slice's net change there is nil apart from `commands-2`-mounted files.

## rust-host — report (2026-12-23)

Nothing was compiled (no cargo, by instruction); every Rust edit is unverified.

### Changed
- Surface paint: new `🖌️pixel-tools/🦀️.rs`; `✍️gesture` (`EditParams`), `⌨️keyboard` (7 tools, Alt+Enter source, two-point gradient, `SampleMask`), `🎯️selection` (mask sampling), `🖥️raster-host` (press, previews, eraser preview, source cursor), `🧹️host-retirement`, `🕹️transform-tool` (`pointer_alt`), crate root.
- wgpu: `🖌️paint2d` (`retouchStroke`/`paintGradient` publish, `setMaskValue` picker), engine sync of `paintTools`.
- Scene: `Paint2dPaintTools`/`Paint2dGradientStop` (Rust, schema, TS type, fixture, initializers, re-exports).
- Raster: config `paintTools` + `SetPaintTools` (`🎚️config/🖌️paint-tools`), schema leaves; command `setPaintTool`; scene helper; `paintGradient` uses the stops; `RASTER_TOOLS` 12 → 19 (keys p, shift+g, s, j, r, k, shift+k); options `🛠️tools/🌈️paint-tools`; terminology; app-assembly, contracts, `🖥️app` retained list, publication fixture, command laws.
- Pencil: at hardness 1 `stroke_segment_coverage` is binary; no change needed. The in-flight vector overlay is still antialiased.

### Still missing (files claimed by others)
- `✏️editor/🔁️action-bridge/🦀️.rs` (held by 3c776f86): without this arm no tool option works from the UI:
  `"setPaintTool" => RasterCommand::SetPaintTool(decode(action, parameter_input(Some(&fold(args, &[("pressed", "value")]))))?),`
- `🧬️schema/📢️fault-notices/🦀️.rs` (held by raster-formats-import): add `raster.paint-tool.invalid` (EN "This tool setting is not valid. Choose a value the control offers." / DE "Diese Werkzeugeinstellung ist ungültig. Einen angebotenen Wert wählen.").

### Verified
- `bun test` Paint2dHost/✍️editing: 106 pass, 0 fail. Surface-paint `🧪️tests/🖌️pixel-tools` (d3-interpolate): 1 pass.

### Not verified
- Compile and all Rust tests; fixture counts in the command laws (62/85) assume the previous 61/84; crate size budgets; live wgpu behaviour (previews, keyboard, picker).

### Needs from a build
- Check: `semio-framework-surface-paint`, ui scene/plugin crates, wgpu engine crates, raster `editor-session`, `commands-paint`, `editor-modes`, `editor`.
- Also run: config TS unit tests (with recent colours): 23 pass, 0 fail.

## react-host

`H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost`, `E` = `H/✍️editing`.

### Behaviour
- `paintPencil` streams through `paintStroke{tool:"pencil"}` like the brush. `retouchClone|Heal|Smudge|Dodge|Burn` dispatch one `retouchStroke` on release (at most 2048 points). `paintGradient` dispatches one `paintGradient` on release, or on the second Enter (arrows move start, then end; Shift 10 px; Escape discards).
- Clone and heal source: Alt-click, or `S` at the pixel cursor. Source and aligned offset are host state only.
- Previews: transparency checkerboard for the eraser (was white), soft edge from hardness, source pixels for clone, heal and smudge, screen/multiply tint for dodge and burn, gradient from the published stops, all clipped to the pixel selection. Brush outline and source cross are an SVG layer.
- EN/DE notices for a locked layer, retouch on a mask and a missing source point.
- `[` `]` `mod+a` `mod+d` `Delete`: the overlay calls `preventDefault`, and the shell's document listener returns on `defaultPrevented`, so none runs twice (tested).
- Delete dispatched `applyFilter{amount:0}`; it now sends `{layerId, filter:"clear"}`.

### Changed
- `E/🖌️tools/🟦️.ts`, `E/🌈️gradient/🟦️.ts` (new), each with `🧪️tests/{🟦️.ts,🔣️.json}`.
- `E/🟦️.tsx`, `H/🟦️.tsx` (passes `brushHardness`, `editingOptions.paintTools`).
- `E/🧪️tests/🟦️.ts` (imports the two new test files), `E/🧪️tests/🖱️selection-focus/🟦️.tsx`, `E/🧪️tests/🧫️fixtures/🖌️tool-gestures/🔣️.json` (new).
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene`: optional `editingOptions.paintTools` in `📄️documents/🟦️.ts` and the editing JSON schema.

### Tests run (all passing)
- `bun test E/🧪️tests/🟦️.ts`: 112 pass (sharp checks gradient geometry and soft-brush coverage).
- `repo test-file E/🧪️tests/🖱️selection-focus/🟦️.tsx`: 83 pass.
- `tsc` on `E/🟦️.tsx` with the renderer tsconfig: no error in `Paint2dHost`; the run reports errors in other modules.

### Not verified
- Not run in a browser: preview appearance and frame cost on large images.
- The pencil preview is antialiased; the committed stroke is not.
- The smudge, dodge and burn previews are approximations of the kernel.
- The `E/📜️script.ts` gate and the ownership test were not run.

### Needed from another slice
- rust-host: `editingOptions.paintTools` appeared in the Rust scene while this slice ran; its field names match the notes. Not compiled or tried end to end from here. While the editor publishes none, the host uses linear, no dither, `midtones` and draws no gradient fill preview (no stops).
- No change is needed in `✏️editor/🖥️app` or `🔌️app-assembly` from this slice.

## tests

`M` = `…/✳️any/🧬️schema/🧬️mutations`. No cargo run: every Rust file below is uncompiled and unrun.

### Added
- Fixtures (8×4 image, source, mutation, expected bytes, undo rectangle, locked refusal): `M/🌈️gradient-fill/🧪️tests/🔣️.json` (linear, radial, translucent in a selection, mask, locked), `M/🖌️retouch-stroke/🧪️tests/🔣️.json` (clone, clone in a selection, heal, smudge, dodge, burn in a selection, locked), `M/🌈️apply-filter/🧪️tests/🎛️effects/🔣️.json` (seven filters, each with and without a selection, locked), `M/🖌️paint-stroke/🧪️tests/✏️pencil/🔣️.json` (bar, disc, diagonal, selection, mask, locked). Printed by `colour-fixtures-generator-2026-12-23.ts` in this folder from the TypeScript twins.
- TypeScript tests next to each (`🟦️.ts`) with the shared reader `M/🖌️pixels/🧪️tests/🧮️cases/🟦️.ts`: `sharp` oracle per tool, leaf schema (Ajv; gradient refuses a foreign target, retouch refuses a mask target), undo as a `sharp` composite of the pinned rectangle.
- Rust: runner `M/🖌️pixels/🧪️tests/🥣️companion/🧮️cases/🦀️.rs` (apply, pixels equal, inverse restores the document, pixel-target gradient/retouch/pencil invert to one `write-pixel-region` of the pinned rectangle, locked layer refused) and one `🦀️.rs` beside each fixture; mounted in the pixels companion crate. `🎟️fixtures/🦀️.rs` takes selections for `GradientFill` and `RetouchStroke`.
- Fault-notice fixture `notFault`: the 13 paint-tool control ids of `🛠️tools/🌈️paint-tools`.

The pencil command mapping (`tool:"pencil"` → brush leaf of hardness 1, both routes) was already covered by `a_pencil_stroke_is_a_brush_stroke_with_a_hard_edge`. No product bug showed in the TypeScript runs.

### Tests run (Bun 1.4.2)
gradient 6/0, retouch 7/0, effect filters 10/0, apply-filter 2/0, pencil 5/0, kernel job 6/0. fault-notices 5 pass, 2 fail.

### Still open
- `🧬️schema/📢️fault-notices/🦀️.rs` is claimed by `raster-formats-import` (not edited). It needs `raster.paint-tool.invalid` (EN "This tool setting is not valid. Choose a value the control offers." / DE "Diese Werkzeugeinstellung ist ungültig. Einen angebotenen Wert wählen."), `raster.gradient.invalid` (EN "A gradient needs two different points. Drag from one point to another." / DE "Ein Verlauf braucht zwei verschiedene Punkte. Von einem Punkt zu einem anderen ziehen."), `raster.retouch.invalid` (EN "This retouch stroke is not valid. Draw it again." / DE "Dieser Retuschestrich ist ungültig. Erneut zeichnen."), `raster.retouch.pixels-only` (EN "Retouching changes pixels only. Switch from painting the mask to the pixels." / DE "Retusche ändert nur Pixel. Vom Malen der Maske zu den Pixeln wechseln."). Its `raster.paint.tool-invalid` text still leaves out the pencil.
- The other fault-notice failures belong to other slices: `raster.content.{font-unknown,alignment-unknown,shape-unknown,member-mismatch,not-editable}`, the `*-requires-retained-work` ids, `raster-shape-kind`, `raster-inspector.content`, and the declared `raster.view-aid.invalid` with no source.
- To compile and run: `semio-s-artifact-raster-raster-mutations-pixels-tests`.

## status at the freeze (2026-12-23, coordinating session)

- Rust: nothing of this slice is confirmed compiled except what raster-geometry reports for `raster-model`, `raster-diff` and `raster-mutations`. Framework pixel tests have not run: `semio-framework-pixels` lib tests stop on `🧩️compositing/✨️effect/🧪️tests` (not this slice), and the `adjust` and `materialize` run was cancelled for the build round.
- TypeScript (bun, raster artifact, pixel adjust/compositing/materialize/editing, Paint2dHost editing): 703 pass, 1 fail ("complete owned suite" needs the repo script invocation).
- Open: four fault notices (`raster.paint-tool.invalid`, `raster.gradient.invalid`, `raster.retouch.invalid`, `raster.retouch.pixels-only`); effect preview and histogram run in one step without progress or cancel; no draggable curve.

## browser checks for the build session

Each item in English and then German, by mouse and by keyboard, followed by one undo and one redo.

1. Add each adjustment layer (brightness/contrast, levels, curves, hue/saturation, colour balance, threshold, posterize, noise) from the catalogue. The composite changes; a layer below is not rewritten.
2. Change every inspector parameter of each. Typing previews on the canvas, Escape drops it, Enter or leaving the field commits once. Tab reaches every control.
3. Curves: add, move by number and remove points. Levels: every field and the channel choice. Both show a histogram.
4. Apply each filter destructively with and without a pixel selection; only selected pixels change. Watch progress and cancel on a large image. On an image above 2^19 pixels the preview says it is reduced.
5. Gradient: drag, linear and radial, edit stops, dither, opacity; keyboard endpoints with arrows and Shift, Enter, Escape.
6. Pencil: hard edge, no antialiasing on the committed pixels.
7. Clone and heal: set the source with Alt-click and with the keyboard; the source cursor shows; without a source a notice appears.
8. Smudge, dodge (each tonal range), burn: one undo step per stroke.
9. All stroke tools on a locked layer (notice), with a selection, and with the mask as paint target (retouch refuses with a notice).
10. Eraser from the toolbar: preview shows transparency. Colour picker: in pixel mode sets the brush colour, in mask mode sets the mask value, in both hosts.
11. Tool options (size, hardness, strength, range, shape, stops) change behaviour; shortcuts p, shift+g, s, j, r, k, shift+k select the tools.
12. Two windows: both users paint and change different parameters of one adjustment layer; both arrive.

## review gaps to fix in the next edit phase (read-only review, 2026-12-23)

1. wgpu: no notice for a stroke on a locked layer (`🗺️surface/🎨️paint` `🖌️pixel-tools`, `✍️gesture`).
2. wgpu: no notice for a clone or heal stroke without a source.
3. wgpu: retouch on a mask is refused only by the command, not at the press.
4. Fault notices: add the four missing ids; the table has `raster.paint.tool.invalid` which nothing emits; `raster.paint.tool-invalid` text leaves out the pencil.
5. wgpu accepts only Alt+Enter for the clone source, React also `S`.
6. Accepted limits unless the build round leaves time: no draggable curve; effect preview and histogram without progress or cancel; stroke previews are approximations.

## unmounted compositor files (asked by the coordinator, 2026-12-23)

`compositing/🗂️layers/📋️plan/🦀️.rs` and `🎟️work/🧪️tests/🎭️root-mask.rs` were never mounted: nothing at `HEAD` references the planner (no commit of `🗂️layers/🦀️.rs` mentions it), and `root-mask.rs` is already listed in the repo's `test-registration/🧪️tests/orphans.json`. No mount was lost and nothing is restored or deleted. The live planning code is in `🗂️layers/🦀️.rs`; the one-line working-tree edit in `📋️plan` has no effect.

## wave2 pressure presets notices

Nothing here is compiled. No existing Rust, manifest or Rust-generating schema was edited.

### Apply (after the build round, from the repository root, in this order)

1. `python3 <ticket>/colour-wave2-pressure-presets-apply.py --check`, then without `--check` (63 files).
2. `python3 <ticket>/colour-wave2-notices-apply.py --check`, then without `--check` (4 files; needs step 1).

Every anchor is asserted; on any miss nothing is written. Both pass `--check` on 2026-12-23, also composed.

### Done in the tree (new files, plus TypeScript that works without Rust)

- `🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/`: Rust law, TS twin, fixture, Rust test, TS test against `sharp`.
- `🔲️pixels/✍️editing/🟦️.ts`: optional `pen` on both brushes.
- `✏️editor/🎚️config/🖌️paint-tools/🖊️presets/`: Rust law, TS twin, fixture (save, delete, step, refusal, undo), tests.
- `✏️editor/🎮️commands/🔭️view/🖊️brush-presets/🦀️.rs` (keys `.` and `,`), `🖌️retouch-stroke/🧪️tests/🦀️.rs`.
- `🗺️surface/🎨️paint/🧪️tests/🚧️tool-refusal/`: fixture and TS test.
- Bun: pressure, pixel editing, presets, tool refusal: 78 pass, 0 fail.

### Design

- Pressure: `RasterStrokePoint.pressure` (0..255) and `RasterBrush.pressureSize/pressureOpacity`, so the stored stroke replays identically. Defaults: size on, opacity off. Mouse, finger, keyboard: 255. Brush, pencil, eraser.
- Presets and the two switches live in `RasterPaintTools` (existing `SetPaintTools`: persisted local, invertible), so no new mutation and no new crate. Choose, save, delete go through `setPaintTool`. New commands only for the two keys, in the view crate. 4 built-ins, 24 user presets.
- Notices: wgpu dispatches the edit it cannot paint (locked layer; clone or heal without source) and the editor refuses it. Retouch on a mask was already refused by the editor. New `raster.paint.no-source`; pencil named in `raster.paint.tool-invalid`; clearer tool, gradient and retouch texts. The other listed notices were not missing: their codes map onto declared ids.

### Open

- Not compiled. Risks: exhaustive struct literals the script does not reach, projection indices 12..14 in `borrowed.rs`, `toggle` icons `pencil` for the pressure switches, crate size limits (editor-session, paint-commands, view).
- wgpu reads `canvas_pen_pressure()` when the scene intent is routed; verify with a real pen that it is still the event's pressure. Native winit desktop reports no tablet pressure for mouse events.
- The live previews (React canvas, wgpu overlay) draw full width; the committed stroke shows the pressure.
- Retouch tools ignore pressure (own coverage in the kernel job; not cheap). The new pen vectors are not counted by the bounded-owner byte accounting.
- No pressured mutation fixture yet (the stroke fixtures get `pressure: 255`), no handler test for the preset options, python reference not extended. Save uses an automatic name from the options bar; a typed name only through the command's `value`.
- Schema catalogue, generated files and `📋️build-owners.json` not regenerated or checked.
- `📢️fault-notices` TS test: it passed 7/7 before the new files; now 6 pass, 1 fail on 8 undeclared literals in files of other work in progress (stroke outline, layer style, merge layers, magic erase, style inspector), none from this task.
- Other sessions are editing the same tree: rerun `--check` right before applying.

## wave2 curves

Draggable curve points as a domain-neutral element, `semio.ui.point-plot@1`, carried by the existing `Component::Extension` (no new component variant). Nothing existing is edited yet: the element is new and unmounted.

New, under `🧰️framework/🔨️modules/🖱️ui/`:
- `🧱️elements/📍️PointPlot/`: props schema, TS geometry and props reader, React component, Rust law (`🦀️.rs`, `PlotState`, no runtime deps), wgpu reader and painter, shared fixture, TS/Rust/component tests.
- `🎯️targets/🧊️wgpu/⚡️events/🧮️control-commit-rules/📍️point-plot/🦀️.rs`: press, drag, release, key glue.

Apply: `python3 colour-wave2-curves-apply.py --check`, then without `--check` (39 edits, 4 new files, all or none; the last `--check` passed). It adds the crate (root and raster workspaces, `📋️build-owners.json`), `UiExternalSlotNode.on_change`, retained state, reconcile, layout, paint, events, accessibility, the React host and registration, `ui-react` exports, and the raster Curves row with EN/DE labels. Then update the locks offline for both workspaces and build.

Behaviour: drag previews live and commits one edit; press on empty plot adds and drags; arrows 1, Shift 10; Delete/Backspace removes; `+`, `=`, `Insert` add; Escape drops an open drag; Tab walks points and leaves at the ends. Mixed multi-selection shows no plot; the numeric rows stay.

Tested: `bun test` on `🧪️tests/🟦️.ts` 6/6 (fixture, d3-shape, ajv); vitest component 4/4 (`colour-wave2-curves-vitest.config.mjs`); `tsc --noEmit --strict` clean on the component and geometry. d3 `curveMonotoneX` uses other slopes, so it matches only on collinear data; elsewhere the test checks endpoints, monotonicity and a deviation bound. Exact curve parity is the Rust test against `curve_table`.

Not verified:
- No Rust was compiled or run (crate, glue, painter, tests, every Rust edit in the script). Signatures were read, not checked.
- The React host, `ui-react` exports and renderer edits were not type-checked (they do not exist until applied).
- No browser or wgpu run: pointer capture, focus walk, accessibility tree, layout height (8 tree lines, 224 px).
- Raster inspector tests that count rows or controls on a Curves layer may need the new row.

## wave2 lock and magic eraser

**Laws.** Lock transparent pixels: a locked pixel takes the edit's colour under the old alpha; if old or new alpha is 0 the old pixel stays. Alpha never changes. Ignored for mask targets. For semi-transparent pixels this is not source-atop: the colour is what the edit produced, only alpha is put back. Eraser, magic eraser, clear (also Delete on a selection) and flips refuse. Magic eraser: similar means every RGBA channel within the tolerance of the seed; contiguous uses the bucket flood, else the whole image; alpha becomes `(a*(255-coverage)+127)/255`, a layer pixel at alpha 0 becomes `[0,0,0,0]`, a mask keeps RGB.

**New, nothing mounted.**
- `🧰️framework/🔨️modules/🔲️pixels/✍️editing/{🔒️alpha-lock,🧽️similar}/` (Rust, TS, fixture, tests).
- `🧬️mutations/{🔒️change-layer-alpha-locked,🧽️erase-similar}/`, `✏️editor/🎮️commands/🧽️magic-erase/`.
- `🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/{🔒️alpha-lock,🧽️erase-similar}/` (chunked path).

**Edited now (TS only, works without Rust).** `Paint2dHost/✍️editing`: tool `magicEraser` (`paintMagicEraser`, dispatches `magicErase`), refusal `alphaLocked` EN/DE, `alphaLocked` read from the layer, 5 rows in the refusal fixture.

**Apply.** `python3 colour-wave2-lock-eraser-apply.py --check`, then without `--check`. All or none, 105 files, `--check` passed on the current tree. Run it after curves, pressure presets and notices; a simulated run after pressure presets and notices passed (config anchors tolerate the preset fields, the proto field number is computed). Curves' own `--check` failed in that last simulation on an anchor in `🧭️event-model-and-focus/🦀️.rs` (its owner's to fix); an earlier simulation of curves followed by this script passed. Binary tags 30 and 31, proto numbers 31 and 32.

**Tested.** `bun test` on the two new kernel test files: 3 pass, 161 expects (one against `sharp` each). `Paint2dHost` tools and editing tests: 117 pass.

**Not verified.**
- No Rust compiled or run, neither the new files nor anything the script edits. `python3 --check` only proves the anchors.
- Script output was not type-checked (TS, schema) and its fixtures (SQLite independent, mode tools) were not run.
- Crate size limits after the new modules (pixels, pixel mutations, paint commands, owned host).
- No Rust-level test of the two leaves, the command or the chunked path (only the kernels have tests); no mutate-raster-1 cases. `KINDS` in the codec bridge already lacks `gradient-fill` and `retouch-stroke`; the script appends the two new kinds only.
- Keys in the snapshot and mutation grammars (`alpha-locked`, `contiguous` as BOOL) follow the neighbouring rules, not a parser run.
- Cut (clipboard) on a locked layer relies on the leaf refusal; check that it does not copy and then report a failure confusingly.
- The React stroke preview is not clipped to existing pixels on a locked layer; the committed result is correct.
- After applying: `check-raster-crates.sh`, the owned-host and editor tests, the surface paint crate and the wgpu paint2d crate.

## prepared edits, state of the list

- Next edit phase (first wave): `colour-wave2-notices-apply.py` (now independent of the pressure slice); add `gradient-fill` and `retouch-stroke` to `KINDS` in `🧬️mutations/🌉️codec-bridge/🦀️.rs` (confirm first).
- After the green base, in this order: `colour-wave2-curves-apply.py` (reported anchor failure in `🧭️event-model-and-focus` when run after the others, and router crates reported at 264,042 of 262,144 bytes: recheck), `colour-wave2-pressure-presets-apply.py`, `colour-wave2-lock-eraser-apply.py`.

## Edit phase before round 2 (2026-12-23)
- Applied `colour-wave2-notices-apply.py`; added `gradient-fill`, `retouch-stroke` to KINDS and to the oracle catalog (no catalog vectors yet, as for `write-pixel-region`).
- `raster_fault_notices` in `🚫️paint-refusal` has no caller; both apps publish `raster_refusal_fault_notices`.
- Second-wave scripts re-checked against the current files while round 2 was due: curves (keyboard-surface anchor) and pressure-presets (`shapeSides` config member, second `PaintEditCommand` literal in `locked_edit`) repaired; curves, pressure-presets and lock-eraser now also apply one after another (simulated in memory, nothing written). Curves router crate is 200527 of 262144 bytes; the 264318 figure it prints includes its sub-crates.

## Scripts and fault notices before round 4 ended (2026-12-23)
- `colour-wave2-notices-apply.py` is applied and now writes nothing. `colour-wave2-lock-eraser-apply.py`: `PixelKeyTool` moved to `🎹️pixel-keys`, anchors repaired. All pending scripts pass `--check` and apply one after another in memory.
- Of the 15 unclassified identifiers only `raster.paint.alpha-locked` is colour; `colour-notice-alpha-locked-apply.py` adds its EN/DE text (edit phase only). The other 14 are stroke/outline, layer style, merge clipping, image tiles, shape sides and inspector style.
- The pressure-presets and lock-eraser scripts now also list their three UI ids under `notFault` in the fault-notice fixture.
- `step-d-asset-accessor-2.patch`: leave lines 34 and 35 of `🔒️alpha-lock/🦀️.rs` as they are.
- Applied `colour-notice-alpha-locked-apply.py` after the source freeze was lifted (2026-12-23).
