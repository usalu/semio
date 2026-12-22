# Raster image editor: feature audit (2026-12-22)

Read-only audit. No builds, tests, servers or git-mutating commands were run, and no source was edited.

## Scope and conventions

- Subject: the raster editor plugin at `✏️s/🔌️plugins/🖨️raster`.
- `SUBSET` below means `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. All paths in the table and gap list are relative to `SUBSET` unless they start with `🧰️framework/` (repo root).
- `🧪` counts are test files found in the feature's own folder or in files that reference the action. "0 own tests" means the command folder has no test file. That is a fact about the folder, not proof that the feature is untested.
- Labels:
  - **complete**: the chain is present end to end (declared control or action, command or mutation, document effect, and at least one test reference). A residual limitation is noted where it matters.
  - **partial**: a link is missing or only some of the behaviour exists. The missing link is named with file:line.
  - **absent**: no source for the feature was found.
- "UI" means a declaration in Rust (manifest, panel, tool, window measure) that the host renders. The plugin contains no front-end source (no `.tsx`, `.html`, `.css` or `.js`), so canvas rendering and DOM behaviour are outside this audit and are listed under "Could not determine".

## Summary

- 80 features assessed.
- **complete: 41**, **partial: 14**, **absent: 25**.

## Feature table

| ID | Feature | Label | Chain and evidence | Missing link or note |
|---|---|---|---|---|
| L1 | Add layer (pixel, group, adjustment) | complete | `addLayer` takes a `kind` select (`🔌️app-assembly/🦀️.rs`, `command_args("addLayer"`); bridge `🔁️action-bridge/🦀️.rs:109`; `🎮️commands/➕️add-layer/🦀️.rs` builds via `create_layer_of_kind` (`🧬️schema/🌳️layer-tree-helpers/🦀️.rs:127`); mutation `🧬️mutations/🌱create-layer`, 1 test file | No test in the command folder itself |
| L2 | Duplicate layer | complete | Inspector row `✏️editor/📌️panels/🔍️inspection/🦀️.rs:153-157`; `🎮️commands/📋️duplicate-layer` (3 test files) | none |
| L3 | Delete layer | complete | Inspector row `inspection/🦀️.rs:153-157`; manifest marks it destructive (`app-assembly`, `action_destructive("deleteLayer")`); `🎮️commands/🗑️delete-layer` (0 own tests); mutation `🧬️mutations/🗑️delete-layer` (1 test) | none |
| L4 | Reorder layers | partial | `moveLayer` declared (`app-assembly/🦀️.rs:177`, interactive job `:236`); `🎮️commands/🚚️move-layer` (2 tests); mutation `🧬️mutations/↔️move-layer` (1 test). Tree rows are only flagged draggable (`✏️editor/📌️panels/🗿️artifact/🦀️.rs:87`); `dropLayerKind` is agent-only (`app-assembly/🦀️.rs:172`) | No raster code dispatches `moveLayer` from the tree or from a drop. No drop binding in raster source (`🔌️app-assembly/🦀️.rs`, `✏️editor/🖥️app/🦀️.rs`). Whether the framework supplies one is undetermined |
| L5 | Group layers | partial | `addLayer` with `kind=group` creates an empty group (`🧬️schema/🌳️layer-tree-helpers/🦀️.rs:127-129`) | No command wraps an existing selection into a group. `moveLayer` could reparent in principle but no UI sends it |
| L6 | Rename layer | complete | Inspector text input, commit on blur (`inspection/🦀️.rs:96-97`, field list `:122`); `patch-layer/🦀️.rs:19` maps `name` to `RenameLayer`; mutation `🧬️mutations/✏️rename-layer` (1 test) | none |
| L7 | Lock layer | complete | Inspector toggle (`inspection/🦀️.rs:87-88`, `locked` disabled when `!can_change_lock` `:107`); `patch-layer/🦀️.rs:20`; mutation `🔒️change-layer-locked` (1 test); protection shown in tree (`artifact/🦀️.rs:86-88`) | none |
| L8 | Layer visibility | complete | Inspector toggle (`inspection/🦀️.rs:87-88`); `setLayerVisible`, `toggleLayerVisible` commands (no own tests); mutation `👁️change-layer-visible` (1 test); tree dims hidden layers (`artifact/🦀️.rs:88`) | none |
| L9 | Layer opacity | complete | Inspector number 0..1, step 0.01 (`inspection/🦀️.rs:100`); `patch-layer` opacity arm; mutation `🌫️change-layer-opacity` (1 test); framework stack applies opacity (`🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🦀️.rs:124,169`) | none |
| L10 | Blend modes | partial | 16-option select (`inspection/🦀️.rs:89-94`); `patch-layer/🦀️.rs:23` passes the string through; framework parses 16 names (`🧩️compositing/🦀️.rs:12,18`) | Mutation takes any string (`🧬️mutations/🎨change-layer-blend-mode/🦀️.rs:15`, schema `🧬️schema/🔣️.json` has no enum). Unknown names fail only at composite time (`🚪️io/🧩️composite-and-media/🦀️.rs:57`), so a bad name can make the document unrenderable. Framework forces `Normal` for pixel layers without an image (`🗂️layers/🦀️.rs:161`). Blend formulas not reviewed |
| L11 | Merge down | complete | Inspector row (`inspection/🦀️.rs:160-162`); manifest `mergeDown` (interactive job); `🎮️commands/🫳️merge-down` (3 tests); mutation tests | Only with the lower normal-blend sibling (manifest text) |
| L12 | Flatten image | complete | Manifest `flattenLayers` ("Bild reduzieren", `app-assembly`); `🎮️commands/🥞️flatten-layers` (7 test files) | none |
| L13 | Merge or flatten a selected set of layers | absent | No command takes a set of layers (only `patchLayers` takes multiple ids) | none |
| M1 | Layer mask: add, remove, enable, invert, link, transform | complete | Inspector rows `inspection/🦀️.rs:129-135`; `patch-layer` mask arms; mutation `🎭️change-layer-mask` (2 tests); masks panel `📌️panels/🎭️masks/🦀️.rs:52-58` | none |
| M2 | Mask from selection | complete | Operations row (`🔍️inspection/🌈️operations/🦀️.rs:34-35`); `🎮️commands/🎭️mask-from-selection` (3 tests); bridge `maskFromSelection` | none |
| M3 | Paint into mask | complete | `setPaintTarget` (`🎮️commands/🎭️set-paint-target`); mask colour in stroke (`🎮️commands/🖌️paint-stroke/🧵️work/🦀️.rs:54`); fill and selection in mask (`operations/🦀️.rs:23-24`) | none |
| M4 | Clipping mask | absent | No clip field on `RasterLayerNode` (`🧬️schema/📐️layer-model/🦀️.rs:135-190`) or on the framework stack layer (`🗂️layers/🦀️.rs:20-23`) | none |
| S1 | Rectangle select | complete | `selectMarquee` tool, key m (`app-assembly/🦀️.rs:250`); `select-pixels` rectangle shape (`🎯️select-pixels/🦀️.rs:182`); method allowlist `:59`; 4 test files | none |
| S2 | Ellipse select | complete | `selectEllipse` tool (`app-assembly/🦀️.rs:251`, no key); ellipse shape (`select-pixels/🦀️.rs:182`) | No keyboard shortcut |
| S3 | Lasso select | complete | `selectLasso` tool, key l (`app-assembly/🦀️.rs:252`); polygon shape, at least 3 points (`select-pixels/🦀️.rs:181`); point cap 4096 (`:142`) | Polygon (straight segments) only |
| S4 | Magic wand | complete (contiguous) | `selectWand` tool, key w (`app-assembly/🦀️.rs:253`); flood selection by tolerance (`select-pixels/🦀️.rs:183`, `PixelFloodSelectionJob::uniform`); tolerance from `setFillTolerance` | Contiguous only, no global or sample-merged option |
| S5 | Colour-range selection | absent | No source found | none |
| S6 | Feather selection | absent | No source found | none |
| S7 | Grow or shrink selection | absent | No source found | none |
| S8 | Invert selection | complete | `select-invert` (`operations/🦀️.rs:28-29`); method `invert` (`select-pixels/🦀️.rs:165`) | none |
| S9 | Select all | complete | `select-all` (`operations/🦀️.rs:28-29`); method `all` (`select-pixels`, stage 6) | none |
| S10 | Deselect | complete | `select-none` (`operations/🦀️.rs:28-29`); method `none` (`select-pixels/🦀️.rs:stage 8`) | none |
| S11 | Selection modes: add, subtract, intersect | complete | Method and mode allowlists (`select-pixels/🦀️.rs:59`); `setSelectionMerge` (`🧵️retained-commands/🦀️.rs:48,114`); composite selection options (`🪟️windows/🖼️composite/☑️options/🎯️selection`) | none |
| P1 | Brush | complete | `paintBrush` tool, key b (`app-assembly/🦀️.rs:254`); brush options (`🛠️tools/🦀️.rs:10-11`); `paint-stroke` (3 tests) and mutation (2 tests); `setBrushSize`, `setBrushOpacity`, `setBrushHardness`, `setBrushColor` declared | none |
| P2 | Pencil | absent | No source found (`pencil`: 1 hit, unrelated) | none |
| P3 | Eraser | partial | `paintEraser` tool, key e (`app-assembly/🦀️.rs:255`); erase path in mutation (`🧬️mutations/🖌️paint-stroke/🦀️.rs:197`, `let erase = payload.tool == "eraser"`); allowlist `RASTER_PAINT_TOOLS` (`:36`) | The plugin never maps tool id `paintEraser` to the stroke value `eraser`. The only raster construction of `PaintStroke` is the abort path with an empty tool (`✏️editor/🖥️app/🦀️.rs:344`). Whether the framework sets `tool` is undetermined |
| P4 | Bucket fill | complete | `paintBucket` tool, key g (`app-assembly/🦀️.rs:256`); `🎮️commands/🪣️fill-region` (3 tests) + mutation (3 tests); tolerance | Contiguous only, no global fill |
| P5 | Fill selection | complete | Manifest `fillSelection`; `🎮️commands/🫗️fill-selection` (1 test); mutation `🫗️fill-selection` (3 tests); operations row `operations/🦀️.rs:23-24` | none |
| P6 | Gradient | absent | No gradient tool, command or mutation (3 hits, none a gradient tool) | none |
| P7 | Clone stamp | absent | No source (276 "clone" hits are Rust `.clone()`) | none |
| P8 | Healing or spot heal | absent | No source | none |
| P9 | Smudge | absent | No source | none |
| P10 | Dodge and burn | absent | Only blend-mode labels (`🗣️terminology/🦀️.rs:110-111`) | none |
| P11 | Colour picker | partial | `sampleColor` tool, key i (`app-assembly/🦀️.rs:257`); measure only (`🛠️tools/🦀️.rs:12`) | No command, mutation or handler consumes `sampleColor`. The tool does nothing. Colour is set by hand via the foreground input (`inspection/🦀️.rs:164-166`) |
| T1 | Text layer and text tool | absent | Layer model has three kinds only (`layer-model/🦀️.rs:135`); no text tool in `RASTER_TOOLS` (`🎭️modes/✏️edit/🦀️.rs:11`) | The `🚪️io/📝️text` folder is document serialisation, not a text feature |
| T2 | Shapes (rectangle, ellipse, line, polygon) | absent | No shape layer or shape tool | none |
| X1 | Move layer on canvas | partial | Numeric `transformX`, `transformY` (`inspection/🦀️.rs:126-127`); `patch-layer` transform arms; `move-layer` command | No on-canvas move tool. `RASTER_TOOLS` has none (`🎭️modes/✏️edit/🦀️.rs:11`) |
| X2 | Scale, rotate, shear layer | partial | Numeric controls (`inspection/🦀️.rs:128`); affine decomposition and recompose in `patch-layer`; `change-layer-transform` (3 tests) | No on-canvas handles. Numeric entry only |
| X3 | Flip pixels horizontally or vertically | complete | `flipHorizontal`, `flipVertical` filters (`operations/🦀️.rs:38-39`); whole-image bypass of selection (`🧬️mutations/🌈️apply-filter/🦀️.rs` via `apply-filter`) | Layer-level flip only by negative scale, typed by hand |
| X4 | Rotate 90 degrees | complete | Clockwise and counter-clockwise rows (`operations/🦀️.rs:42-43`); operations `rotateClockwise`, `rotateCounterclockwise` (`🧬️mutations/🔄️transform-image/🦀️.rs:20`); `🎮️commands/🔄️transform-image` (3 tests) + mutation (3 tests) | none |
| X5 | Rotate pixels by arbitrary angle | absent | `RASTER_IMAGE_TRANSFORMS` allows quarter turns only (`🔄️transform-image/🦀️.rs:20`) | Free-angle layer rotation exists only as a non-destructive affine (X2) |
| X6 | Crop to selection | complete | Row `operations/🦀️.rs:46`; streamed job `🎮️commands/🖼️pixel-edit/🦀️.rs:50-51` truncates `cropToSelection` to `crop` (`:51`) | Sync path inconsistency: `invalid_field` accepts only four operations (`🔄️transform-image/🦀️.rs:20,59`) and `transform_image_leaf` (`🎮️commands/🔄️transform-image/🦀️.rs:53`) does not map `cropToSelection`. The UI routes via the job, so it works. Latent defect if the sync command is used |
| X7 | Numeric crop and resize from the image grid | complete | Grid fields and bilinear toggle (`operations/🦀️.rs:57-68`); `resolve_configured_grid` maps `resizeFromGrid` and `cropFromGrid` (`🎮️commands/🔄️transform-image/🦀️.rs:42-47`) | none |
| X8 | Document canvas size and canvas resize | absent | Only a viewport size exists (`layer-model/🦀️.rs:21-25`). The image grid is an operation parameter, not the document canvas | none |
| X9 | Image resize with resampling | complete | `resize` with `bilinear` flag (`TransformImage` in `🔄️transform-image/🦀️.rs`); grid bilinear toggle (`operations/🦀️.rs:64-65`) | Nearest and bilinear only. No bicubic or Lanczos found |
| A1 | Levels | absent | Stack accepts only `brightnessContrast` (`🚪️io/🧩️composite-and-media/🦀️.rs:52`; `🧵️prepare/🦀️.rs:38`) | none |
| A2 | Curves | absent | No source | none |
| A3 | Hue and saturation | partial | Saturation pixel filter (`🧬️mutations/🌈️apply-filter/🦀️.rs:21-33`, `85-100`) | No hue control, no adjustment layer for hue or saturation |
| A4 | Brightness and contrast | complete | Pixel filters (`apply-filter/🦀️.rs:26-27`); adjustment layer (`inspection/🦀️.rs:139-141`, `composite-and-media/🦀️.rs:52-54`); `change-layer-adjustment-parameter` (3 tests) | none |
| A5 | Blur | complete | Filter range 0..16 integer (`apply-filter/🦀️.rs:32`); `Blur(u8)` (`apply-filter/🦀️.rs`, operation match) | Gaussian vs box not determined (framework) |
| A6 | Sharpen | complete | Filter range 0..5 (`apply-filter/🦀️.rs:33`); operation via default arm `_ => PixelOperation::Sharpen` (`:100`) | Mapped by fallthrough, not an explicit arm |
| A7 | Noise (add or reduce) | absent | No source | none |
| A8 | Invert | complete | Filter `invert` (`apply-filter/🦀️.rs:21`); operation (`:88`); operations row | none |
| A9 | Other pixel filters: grayscale, gamma, threshold, posterize, clear | complete | Filter list (`apply-filter/🦀️.rs:21-31`), operations (`:89-99`), schema enum (`🎚️config/🌈️filter-options/🧬️schema/🔣️.json`) | none |
| H1 | Undo, redo and editable history | complete | Keybindings `mod+z`, `mod+shift+z` (`app-assembly/🦀️.rs:265-266`); undo and redo referenced by 7 and 4 test files; edits are leaf-based and replayable (action descriptions, e.g. `paintStroke`) | Keybinding set is minimal (see U2) |
| K1 | Copy and cut layer pixels | partial | Copy and cut job (`📋️clipboard/✂️copy/🦀️.rs:1-2`, `:86-87`) | No manifest action or keybinding registers copy or cut in raster source. Reachability undetermined |
| K2 | Paste | partial | Paste building blocks (`📋️clipboard/📌️paste`); PNG import as layer via `importPngFile` (`app-assembly`), job route `🖥️app/🦀️.rs:214` | No paste action or keybinding in raster source |
| Z1 | Zoom | complete | `setCameraZoom` (`app-assembly`, `🎮️commands/📷️camera`, 2 tests); composite zoom options (`🪟️windows/🖼️composite/☑️options/🔍️zoom`) | none |
| Z2 | Pan | complete | Utility `panCanvas` (`app-assembly/🦀️.rs:261-264`), active in composite and navigator | Space-drag pan not declared |
| Z3 | Recenter | complete | `recenterComposite` (`app-assembly`, view action, 2 tests) | none |
| Z4 | Rulers | absent | No source | none |
| Z5 | Guides | absent | No source | none |
| Z6 | Snapping | absent | No source ("snap" hits are snapshot only) | none |
| I1 | Import PNG | complete | `import_stdio_kinds: ["stdio.png"]` (`app-assembly/🦀️.rs:120`); `importPng`, `importPngFile`; `🎮️commands/📥️import-png` (3 tests) | none |
| I2 | Import JPEG, GIF, BMP, TIFF, WebP | absent | Only `stdio.png` declared (`app-assembly/🦀️.rs:120`). A BMP import deserializer exists in `🚪️io/📥️import` but is not wired to raster import | none |
| I3 | Export PNG | complete | Shell command and description (`app-assembly`); `exportPng` interactive job; media export contract (`✏️editor/🖥️app/🦀️.rs:133`); `🎮️commands/📤️export-png` (4 test refs) | none |
| I4 | Export JPG, GIF, BMP, TIFF, SVG, JSON | partial | Composers registered (`🚪️io/🎹️derived-composition-and-registry/🦀️.rs:167-215`) | No raster action for these; UI route not in raster source |
| I5 | PSD and layered formats | absent | No source | none |
| I6 | Save and open native document | complete | Artifact formats: `🚪️io/💾️binary`, `📝️text`, `🪶️sqlite`; document lifecycle through the framework | UI route is framework-side |
| C3 | ICC and colour profiles | absent | Output colour space hard-coded `Rgba` (`🚪️io/🧩️composite-and-media/🦀️.rs:174`); no profile handling | none |
| C4 | Bit depth above 8 bits | absent | RGBA output only (`composite-and-media/🦀️.rs:174`); no higher-depth type found | Inferred from the RGBA constant, not from a full type trace |
| U1 | English and German labels | complete | `🗣️terminology/🦀️.rs`: 110 `native_en` and 110 `native_de` pairs; panel and action labels use `LocalizedLabel::native` | none |
| U2 | Keyboard shortcuts | partial | Eight tool keys (`app-assembly/🦀️.rs:249-257`) and `mod+z`, `mod+shift+z` (`:265-266`) | No copy, paste, delete, brush-size, swap-colour or space-pan keys. Ellipse has no key |
| U3 | Accessibility | partial | Controls carry localized labels and descriptions (`inspection/🦀️.rs:97`, `artifact/🦀️.rs:87-88`) | No raster-level focus, keyboard canvas or screen-reader model in plugin source. Rendering is framework-side and not verified |
| U4 | Multi-user (presence, concurrency) | partial | Presence schema: camera, brushSize, brushOpacity, activeUtilityId (`✏️editor/👥️presence/🧬️schema/🔣️.json`); optimistic guards (`expected` in `patch-layer/🦀️.rs:20`, `change-layer-mask`) | No conflict UI found in raster source. Live multi-user not run |

## Ranked gaps

Ranked by user value first. "Touches" lists the files a fix would change. Clusters at the end say which gaps can run in parallel without editing the same files.

1. **Free transform on canvas (X1, X2).** Add a move, scale, rotate and shear tool with handles. Touches `✏️editor/🔌️app-assembly/🦀️.rs` (tool declarations), `✏️editor/🎭️modes/✏️edit/🦀️.rs` (`RASTER_TOOLS`), `✏️editor/🎭️modes/✏️edit/🛠️tools/🦀️.rs`, a new tool module, `✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️composite/🦀️.rs`, `✏️editor/🖥️app/🦀️.rs` (pointer dispatch), `✏️editor/🎮️commands/🩹️patch-layer/🦀️.rs` or a new command.
2. **Layer drag-reorder and reparent in the tree (L4, L5).** Bind the tree drop to `moveLayer`, and add group-from-selection. Touches `✏️editor/📌️panels/🗿️artifact/🦀️.rs`, `✏️editor/🔌️app-assembly/🦀️.rs`, `✏️editor/🖥️app/🦀️.rs`.
3. **Keyboard shortcuts and copy, cut, paste (U2, K1, K2).** Register copy, cut, paste, delete, brush size, swap colours, space-pan and the missing tool keys. Touches `✏️editor/🔌️app-assembly/🦀️.rs` (keybindings `:265-266`), `✏️editor/📋️clipboard/✂️copy/🦀️.rs`, `✏️editor/📋️clipboard/📌️paste/`.
4. **Import of JPEG, GIF, BMP, TIFF, WebP (I2).** Extend `import_stdio_kinds` and wire the existing io deserializers to raster import. Touches `✏️editor/🔌️app-assembly/🦀️.rs:120`, `✏️editor/🎞️reserved-import/`, `🚪️io/📥️import/`.
5. **Colour picker behaviour (P11).** Make `sampleColor` sample a pixel into the foreground colour. Touches `✏️editor/🎮️commands/` (new `sample-color` command), `✏️editor/🔁️action-bridge/🦀️.rs`, `✏️editor/🔌️app-assembly/🦀️.rs`, `✏️editor/🖥️app/🦀️.rs`.
6. **Blend-mode validation (L10).** Add an enum to the schema and reject unknown names in the mutation and `patch-layer`, so a document cannot become unrenderable. Touches `🧬️schema/🧬️mutations/🎨change-layer-blend-mode/🦀️.rs`, its `🧬️schema/🔣️.json`, `✏️editor/🎮️commands/🩹️patch-layer/🦀️.rs:23`.
7. **Document canvas size and canvas resize (X8).** Add canvas width and height to the snapshot and a canvas-resize mutation. Touches `🧬️schema/📐️layer-model/🦀️.rs`, `🧬️schema/📸️snapshot/`, a new `🧬️mutations/` folder, a new command, `🚪️io/🧩️composite-and-media/`.
8. **Selection feather, grow, shrink and colour range (S5, S6, S7).** Touches `🧬️schema/🎯️selection/`, `✏️editor/🎮️commands/🎯️select-pixels/🦀️.rs` (method allowlist `:59`, shape `:181-183`), `✏️editor/🎯️selection/🦀️.rs`, composite selection options.
9. **Text layer and text tool (T1).** New layer kind, mutation, command, tool, inspector fields and framework text rasterisation. Touches `🧬️schema/📐️layer-model/🦀️.rs` (enum `:135`), a new mutation folder, a new command, `🔌️app-assembly/🦀️.rs`, `🛠️tools/`, `🔍️inspection/🦀️.rs`, `🚪️io/🧩️composite-and-media/`.
10. **Clipping masks (M4).** Add a clip flag to the layer model and stack, and a composite rule. Touches `🧬️schema/📐️layer-model/🦀️.rs`, `🚪️io/🧩️composite-and-media/🧵️prepare/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🦀️.rs`.
11. **Levels, curves, hue and saturation, noise (A1, A2, A3, A7).** Add adjustment kinds and a noise filter. Touches `🚪️io/🧩️composite-and-media/🦀️.rs:52-54`, `🧵️prepare/🦀️.rs:38`, `🧬️schema/🧬️mutations/🎚️change-layer-adjustment-kind/` and `…-parameter/`, `🧬️schema/🧬️mutations/🌈️apply-filter/🦀️.rs`, `🎚️config/🌈️filter-options/🧬️schema/🔣️.json`, `📌️panels/🔍️inspection/🦀️.rs:139-141`, `🔍️inspection/🌈️operations/🦀️.rs:38-40`, framework compositing.
12. **Gradient tool (P6).** Touches a new tool and command, `🔌️app-assembly/🦀️.rs`, `🛠️tools/🦀️.rs`, `🔁️action-bridge/🦀️.rs`, a new mutation modelled on `🪣️fill-region`.
13. **Pencil, and eraser wiring (P2, P3).** Pencil is a new tool. For the eraser, verify the framework sets `tool` to `eraser` and, if not, map `paintEraser` in raster source. Touches `✏️editor/🖥️app/🦀️.rs`, `✏️editor/🎮️commands/🖌️paint-stroke/`, `🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs:36,197`, `🔌️app-assembly/🦀️.rs:255`.
14. **Merge or flatten selected layers, group selection (L5, L13).** Touches `✏️editor/🎮️commands/🫳️merge-down/`, a new command, `🧬️schema/🧬️mutations/🗂️layers/`, `🔌️app-assembly/🦀️.rs`.
15. **Rulers, guides, snapping (Z4, Z5, Z6).** Touches `🧬️schema/📸️snapshot/` (guides), `🪟️windows/🖼️composite/🦀️.rs`, composite options, `✏️editor/🖥️app/🦀️.rs`.
16. **Clone stamp, healing, smudge, dodge and burn (P7 to P10).** New tools and commands. Touches the same app-assembly and tools files as gap 12.
17. **Shape tool and shape layer (T2).** Touches the same files as gap 9.
18. **Colour management and bit depth (C3, C4).** Touches `🧬️schema/🖼️image-payload/`, `🚪️io/🧩️composite-and-media/🦀️.rs:174`, export serialisers `🚪️io/📤️export/`, framework pixel crates (external).
19. **Export to other formats and PSD (I4, I5).** Touches `🚪️io/🎹️derived-composition-and-registry/🦀️.rs`, export UI in `🔌️app-assembly/🦀️.rs`, a new PSD bridge.
20. **Arbitrary-angle pixel rotate (X5).** Touches `🧬️schema/🧬️mutations/🔄️transform-image/🦀️.rs`, `🎮️commands/🔄️transform-image/🦀️.rs`, `🌈️operations/🦀️.rs`.
21. **Sync-path inconsistency for crop to selection (X6).** Map `cropToSelection` in `transform_image_leaf` and `invalid_field`, or remove the UI row. Touches `🎮️commands/🔄️transform-image/🦀️.rs` and `🧬️mutations/🔄️transform-image/🦀️.rs`.
22. **Multi-user conflict handling (U4).** Verify and add conflict UI. Read-only verification first; touches `👥️presence/` and window presence code.
23. **Accessibility (U3).** Verify framework rendering, then add a raster focus model if the framework lacks one. Touches `inspection/🦀️.rs`, `artifact/🦀️.rs`, the composite window.

### Parallel clusters (file-disjoint)

- **Cluster A, serialise inside the cluster.** Gaps 1, 2, 3, 4, 5, 12, 16, 17 all touch `🔌️app-assembly/🦀️.rs` and/or `🖥️app/🦀️.rs`. Do not run these concurrently.
- **Cluster B, parallel with each other and with A.** Gap 6 (blend schema and `patch-layer`), gap 8 (`select-pixels` and `🎯️selection`), gap 11 (adjustment and filter schema, inspection), gap 21 (transform-image command and schema). Gap 6 and gap 18 both touch `composite-and-media/🦀️.rs` at different lines, so serialise those two.
- **Cluster C, new layer kinds, serialise with each other.** Gaps 7, 9, 10, 14 and 15 all touch `layer-model/🦀️.rs` or the snapshot. Gap 9 and gap 17 share their files.
- **Cluster D, verification only, safe to run in parallel.** Gaps 13 (eraser link), 22 (multi-user), 23 (accessibility). These are read-only until a verdict is reached.

## Confirmed in source

- Layer model: three kinds (pixel, group, adjustment), each with id, name, visible, locked, opacity, free-string blend mode, transform and optional mask (`🧬️schema/📐️layer-model/🦀️.rs:135`). No clip, text or shape field.
- Command enum: 37 variants (`🎮️commands/🦀️.rs:75-113`). The action bridge maps 36 names (`🔁️action-bridge/🦀️.rs:109-139`). `importPngFile` is not in the bridge and is reached via a job route (`🖥️app/🦀️.rs:214`).
- Tools declared: nine (`🔌️app-assembly/🦀️.rs:249-257`, `🎭️modes/✏️edit/🦀️.rs:11`). Keybindings: two (`:265-266`).
- Filters: 13 kinds with ranges (`🧬️mutations/🌈️apply-filter/🦀️.rs:20-33`). Adjustment layers: brightness and contrast only (`composite-and-media/🦀️.rs:52`).
- Selection methods: rectangle, ellipse, lasso, wand (contiguous), all, invert, none (`🎯️select-pixels/🦀️.rs:59`). Modes: replace, add, subtract, intersect.
- Transform operations: quarter turns, resize, crop (`🧬️mutations/🔄️transform-image/🦀️.rs:20`). The streamed job also handles `cropToSelection` (`🖼️pixel-edit/🦀️.rs:51`).
- Blend modes: 16 names parsed in the framework (`🧰️framework/.../🧩️compositing/🦀️.rs:12-20`). Unknown names are rejected only at composite time (`composite-and-media/🦀️.rs:57`). Pixel layers without an image are forced to Normal (`🗂️layers/🦀️.rs:161`).
- Colour space: fixed `Rgba` output (`composite-and-media/🦀️.rs:174`).
- Import: `stdio.png` only (`app-assembly/🦀️.rs:120`).
- Localisation: 110 English and 110 German label pairs (`🗣️terminology/🦀️.rs`).
- Earlier ticket note `raster-feature-acceptance-audit-2026-12-10.md` says headed checks covered a representative action, not all declared actions. That note is dated and was not re-run.

## Could not determine

- **Eraser tool value.** Whether the framework sets the stroke `tool` to `eraser` for the `paintEraser` tool. Raster source has no mapping (see P3).
- **Tree drop dispatch.** Whether the framework binds a drop on draggable tree rows to `moveLayer` (L4).
- **Copy, cut and paste reachability.** Whether the framework routes shell copy and paste to the raster copy job (K1, K2).
- **Canvas rendering, pointer and keyboard behaviour, and accessibility.** The plugin has no front-end source. Rendering is framework-side (U2, U3, the canvas part of gap 1).
- **Blend-mode formulas.** Whether the 16 framework formulas are correct. Not reviewed.
- **Export UI route** for JPG, GIF, BMP, TIFF, SVG and JSON (I4).
- **Default kind of a new adjustment layer.** `create_adjustment_layer` was not read.
- **Resampling quality.** Whether the framework's bilinear is correct and whether any higher-quality filter exists outside raster source (X9).
- **Bit depth.** Inferred from the RGBA constant, not from a full type trace of the image payload (C4).
- **Test status.** No test was run, so no test passes or failures are claimed.
- **Earlier claims.** The ticket note `explore-raster-crate.md` reports unresolved `#[path]` mounts. That was not re-verified and is out of this audit's scope.
