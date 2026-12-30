# 📋️ 2D engine gap list

**Status updated 2026-12-23 from reading code only. Nothing was compiled, tested or run.** "live" = the working tree (stack A applied); "queued" = only in the tree after stacks B, C, D (`generation2d-next/stack-tree.py tree … end`). Line numbers are those of the patched tree. PRE = `🌊️flow/🖼️preview/✏️drawing/🦀️.rs`.

Source: the `generation2d-audit-*.md` reports (Haiku, from reading code, nothing run). A fix agent confirms each item with a failing test before changing it; refuted items are marked here. Status: `open`, `assigned`, `fixed` (with run id), `refuted`.

Paths: EXT = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw`, KER = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing`, MOD = `🧰️framework/🔨️modules/◻️2d`, G2D = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Wrong results

| # | Gap | Evidence | Owner | Status |
|---|---|---|---|---|
| 1 | Transform composition order reversed for non-commuting operators (establish convention first) | KER `🧱️kernel-impl/🦀️.rs:53-62` | kernel | fixed (live): KER `🧱️kernel-impl/🦀️.rs:97-102`, convention `step · existing` stated in `🧰️kernel-trait-and-engine/🦀️.rs:30-38` |
| 2 | Clip and boolean operands ignore transforms; group/text operands silently empty | KER `🗄️store-and-geometry/🦀️.rs:116-127` | kernel | fixed (live): KER `🧱️kernel-impl/🦀️.rs:221-247`; text is refused as operand (`:226-228`) |
| 3 | A second clip overwrites the first; group clip becomes no clip | KER `🧱️kernel-impl/🦀️.rs:117-119` | kernel | fixed (live): KER `🧱️kernel-impl/🦀️.rs:154-160`, `🗄️store-and-geometry/🦀️.rs:28-35,199-210` |
| 4 | Scene bounds ignore transforms, line, polygon, path | KER `🗄️store-and-geometry/🦀️.rs:216-241` | kernel | fixed (live): KER `🗄️store-and-geometry/🦀️.rs:306-321` (bounds still start at the 512×512 default canvas; text box is an estimate, `:299-304`) |
| 5 | Boolean tolerance fixed at 0.01 drawing units: tiny circles become diamonds | KER `🧱️kernel-impl/🦀️.rs:173` | kernel | fixed (live): KER `🧱️kernel-impl/🦀️.rs:261-270` |
| 6 | Non-finite, zero and negative inputs accepted | KER `🧱️kernel-impl/🦀️.rs:7-72` | kernel | fixed (live): KER `🚨️refusal/🦀️.rs:73-170`, `🧱️kernel-impl/🦀️.rs:11-101,147-152,291-295`; zero sizes are accepted on purpose; the 0..1 colour range is checked by EXT `🧰️values/🦀️.rs:91` |
| 7 | Non-numeric points, colours, widths silently become defaults; negative stroke width accepted | EXT `🦀️.rs:47-65,278-334` | operators | fixed (live): EXT `🎨️style/🦀️.rs:35-66`, `🧰️values/🦀️.rs:41-125`, `🗃️operators/✍️authoring/🦀️.rs:47-48` (flow); the `read_number` message is English only |
| 8 | Rotate takes radians without saying so; decided: degrees at the operator interface (3D agreement pending) | KER `🧭️kernel-types-and-path-segments/🦀️.rs:125-128` | operators | fixed (live): EXT `🧰️values/🦀️.rs:23`, `🔀️arrange/🦀️.rs:40-43`; the kernel stays in radians |
| 9 | Painter reads `font`, kernel emits `family`: all text is sans-serif | MOD `🟦️.ts:166` | painter | fixed (live): PRE `:120-132`, canvas `📐️Canvas2dHost/🎨️paint/🟦️.ts` (`drawSceneNode`, requires a catalogue family); MOD `🟦️.ts:124-126,161` |
| 10 | Unfilled shape invisible in preview, black in export | MOD `🟦️.ts`, KER export | kernel, painter | fixed (live): unfilled is `none` in both, KER `🧾️svg-and-pdf-export/🦀️.rs:139`, MOD `🟦️.ts:151`; default black fill only for text (`🗄️store-and-geometry/🦀️.rs:214`). Follow-up: an unstyled shape shows nothing (production gaps) |
| 11 | Exports drop clip and gradient fills | G2D `🚪️io/🦀️.rs:186-277`, KER `🧾️svg-and-pdf-export` | kernel, export | fixed (live): G2D `🚪️io/🦀️.rs:206-285` carries gradient, clip, fill rule, dash, cap, join; KER `🧾️svg-and-pdf-export/🦀️.rs:130-160,298-360`. DXF cannot hold them and reports losses (not verified) |
| 12 | PDF ignores text family, size, dash, cap, clip | stdio pdf-1.7 serializer | codecs (PDF, PNG) | fixed (live): `🧿️semio/…/🖊️drawing/🚪️io/📤️export/…/📖️pdf/🔖️1.7/✳️any/🦀️.rs:113-130` (cap, join, miter, dash), `:132` (clip), `:247-300` (text family, size) |
| 13 | Delete-widget leaves dangling synapses | G2D `🧬️schema/🧬️mutations/🗑️delete-widget/🔺️diff` | document | fixed (live): G2D `🧬️schema/🧬️mutations/🗑️delete-widget/🔺️diff/🦀️.rs` (cascades up to 1024 synapses) |
| 14 | Evaluation inference swallows errors | G2D `🚪️io/📝️text/📸️snapshot/🦀️.rs:358` | document | fixed (live): G2D `🚪️io/📝️text/📸️snapshot/🦀️.rs:159-203` |
| 15 | connect-synapse accepts self-loops and cycles; no-op inverse refused | G2D `🧬️mutations/🔗️connect-synapse` | document | fixed (live): G2D `🔗️connect-synapse/🔺️diff/🦀️.rs:11-31`, `↩️inverse/🦀️.rs:7-14` (a refused wire inverts to nothing) |
| 16 | edgeCount counts dangling synapses | G2D `🧭topology/🦀️.rs:46-47` | document | fixed (live): G2D `🧬️schema/🦀️.rs:224-227`, `💡️inferences/🧭topology/🦀️.rs:29,66` |
| 17 | Round offset exceeds its tolerance for large radius / small tolerance (no caller yet) | MOD `🧱️regions/🦀️.rs:221-222` | engines | fixed (live): MOD `🧱️regions/🦀️.rs:337-350,370` refuses a too fine tolerance (`RoundToleranceTooFine`) instead of exceeding it; still no product caller of round joins (EXT `🛤️paths/🦀️.rs:273` uses miter) |

## Missing promised features

| # | Gap | Evidence | Owner | Status |
|---|---|---|---|---|
| 18 | Manifest drift: `draw.draw.drawing` unimplemented, `family`/`projection` missing | EXT `🧩️component/🔣️.json` | operators | partial: source registers 71 operators and the `projection`/`name` fields (EXT `🦀️.rs:152-166,197-271`), but the committed `🧩️component/🔣️.json` (Dec 20) still lists 20 operators incl. `draw.draw.drawing`. It is generated, not hand-edited: `components describe flow-extension-draw` writes it (`🎛️commands/🚀️release/🟦️.ts:20-50`); the ticket `start-build.sh` runs describe against a source snapshot, so whether the live file gets refreshed is not verified. Left: run describe on the live tree |
| 19 | Stroke cap, join, miter, dash unreachable | EXT `🦀️.rs:279` | operators | fixed (live): EXT `🎨️style/🦀️.rs:35-66`, `🦀️.rs:230` (stale descriptor hides the ports until row 18 is done) |
| 20 | Radial gradient, XOR, n-ary union, opacity, fill rule have no operator | KER trait | operators (wave 2) | fixed (live): EXT `🦀️.rs:232,234,253-256` (fill rule, radial, xor, n-ary booleans), `:231` (opacity) |
| 21 | Stroke outline engine has no product caller | MOD `🛤️path/🖊️stroke` | wave 2 | partial: the stroke outline engine now has product callers (raster `🖼️content-render/🦀️.rs:364`, drawing picking `🎯️picking/🎨️paint/🦀️.rs:69`); no flow draw operator turns a stroke into an outline |
| 22 | Booleans have no progress or cancellation; global mutex held | KER `🧱️kernel-impl/🦀️.rs:176-189` | kernel | partial: boolean operators run in turns via `boolean_job` (EXT `🔀️arrange/🦀️.rs:322-346`); union of group operands (KER `🧱️kernel-impl/🦀️.rs:239-247`) and `draw.clip.apply` (`🔀️arrange/🦀️.rs:387-393`) still run in one synchronous step under the kernel lock |
| 23 | No third-party oracle for booleans, regions, trace | MOD | engines | fixed (live): MOD `🔀️booleans/🧪️tests/🟦️.ts:4-5,44-46`, `🧱️regions/🧪️tests/🟦️.ts:4-5`, `🔍️trace/🧪️tests/🟦️.ts:5` (polygon-clipping, sharp) |
| 24 | German missing in mutation diagnostics and fault texts | G2D `🧬️schema` | document | partial: labels, fault notices (`🕹️play-app-editor/🦀️.rs:45-46`) and composer reports (`🚪️io/🦀️.rs:121`) are en/de; mutation diagnostic messages are English only (`🔗️connect-synapse/🔺️diff/🦀️.rs:13-28` and the other diffs), the shell localizes only the title by code (`🎚️shell-model/🟦️.tsx:89`) |
| 25 | Export accepts only SVG although a PDF serializer exists | G2D `✏️editor/📤️svg-file/🦀️.rs:59-60` | export | fixed (live): G2D `🚪️io/📤️export/🗂️formats/🦀️.rs:46-58` offers SVG, PDF, PNG, DXF |
| 26 | SVG export refuses several or nested drawings | G2D `📥️source/🔎️selector/🦀️.rs:243,274` | export | fixed (live): G2D `✏️editor/📤️svg-file/📥️source/🔎️selector/🦀️.rs:11-46` |

## Useful additions (wave 2)

Arc and Bezier path builder, smooth curve, regular polygon, star, rounded rectangle, pivot rotate/scale, matrix and mirror operators, offset and trace operators, bounds query. — **fixed (live): EXT `🦀️.rs:204-228,236-241,258-266`. No trace operator (MOD `🔍️trace` has no flow caller): open**

## Import and export

Waiting for `generation2d-audit-io.md`. — **superseded: SVG/DXF/DWG/PDF import is live (`✏️editor/🦀️.rs:223-230`), export in row 25; DXF fidelity fixed (queued: `18-dxf-import.patch`)**

## Document length unit (agreed with the 3D session, open)

- Reuse `LengthUnit` (mm, cm, m, km, in, ft) from `🧰️framework/🔨️modules/🧮️expression/🌳️tree`; no second definition. — **fixed (queued: `b4-length-unit.patch`)**
- Required `lengthUnit` on the generation2d document root, no default on read; new documents and shipped examples set `mm`. — **fixed (queued: `b4-length-unit.patch`, `🧬️schema/📸️snapshot/🦀️.rs`)**
- Dimensionless numbers on length ports, coordinates and tolerances are in that unit. Changing it is its own mutation and does not rescale. — **partial: queued `b4-length-unit.patch`; `change-length-unit` exists but no command or UI dispatches it**
- `Expr` literals are SI metres and must be converted. px, pt, pc are SVG codec concerns (96 px = 1 in). — **open (nothing to convert today: no `Expr` literal reaches generation2d, `b4-notes.md`)**
- SVG export: width and height in the unit, viewBox in document units. — **fixed (queued: `b4-length-unit.patch`)**

## Order and gates (parent decision)

- Wrong results (1 to 17) first, with a fleet compile verdict before wave 2. Verdict order: flow drawing kernel, draw extension, 2d module, generation2d, serializers. Compile errors are fixed before anything else. — **code fixed, see rows; fleet compile verdict not established by this reading**
- Cross-owner changes are applied by one integration agent after the owners finish, so catalogue, manifest, fixtures and generation2d agree. — **process rule, no status**
- List-to-scalar input matching and German operator and channel labels belong to the flow-core agent (neural engine); not solved in the draw extension. — **partial: flow extension translations exist (EXT `🌐️translations/🔣️.json`); list rule is row "single drawing" below**
- Generated descriptors are not edited; the parent regenerates them after the build. — **open for draw: see row 18**

## Product gaps found while writing journeys (open, details in generation2d-fix-journeys.md)

- Preview widget cannot be wired by keyboard: its input port id is empty, the same as "Choose". — **fixed (live: `07-keyboard-connect.patch` applied, `🔌️keyboard-connection/🟦️.tsx`)**
- A slider added from the catalogue has no accessible name. — **open: `✏️editor/🎮️commands/🧩️add-widget/🦀️.rs:38-39` sends `label: ""`**
- "Connect Ports" and "Remove Widget" commands fire without the ids they need. — **fixed (live: `✏️editor/🦀️.rs:289` and arguments declared by 07)**
- Import needs a file chooser the journey framework cannot drive (no import journey). — **open (test coverage, `19-notes.md`)**

## Found while fixing

- The 2D preview is painted by the layer projection (`🚪️io/📝️text/📸️snapshot`) and the shared canvas painters, not by `◻️2d` `paintDrawingScene` (no production caller). Projection defects: assigned. Native painter gradient differences: shared renderer, report to parent. — **projection defects fixed for gradient, dash, clip, fill rule (PRE `:236-271`); new ones in the production gaps (all intermediates painted, handle-hash order)**
- note's own DXF/DWG code writes y-down unchanged (mirrored in CAD). — **not re-checked here (outside generation2d): open**

## Wave 2 (after the first batch compiles)

- Native canvas2d gradients: degenerate gradients differ from web and gradient text is one colour. Evidence: `📺️renderer/🧑‍🎨engine/🧱️elements/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs:87` onward, details in `generation2d-fix-painter.md`. A gradient with no extent paints the last stop's colour (SVG rule). Others edit this renderer folder (g1-m15, g1-m21): keep changes small and check recent edits first. — **partial: degenerate gradients handled (`🖼️scene-nodes-and-image-upload/🦀️.rs:298-305`); gradient text is still one colour (`:244`)**

## Integration pass (after the first batch compiles)

- Draw booleans must use `boolean_job` (progress, cancel) instead of running under the kernel lock. — **fixed (live): EXT `🔀️arrange/🦀️.rs:322-346`**
- Scene-read wire (`🔐️scene-read/🔣️wire`) refuses text with a stroke other than butt/miter/no dash, so no text reply reaches the preview. — **fixed (live): EXT `📡️text/🦀️.rs:161-216`**
- Editor `🧵️retained-commands` replaces a faulted operator's message with fixed English text; viewer `👷️work.rs` drops it. — **fixed (live): `🧵️preview-eval/⏯️tool-run/🦀️.rs:30`, viewer `👷️work.rs:117`**
- Draw fault messages in German; `txt` export registration; progress and cancel on composer exports. — **partial: German faults via EXT `🧰️values/🦀️.rs:18`, `txt` registered (`🚪️io/🦀️.rs:14,167`); open: `read_number`/`read_text` English only (`🗃️operators/✍️authoring/🦀️.rs:47-70`), composer exports have no progress or cancel**
- Native canvas2d: unfilled text takes the stroke colour and text strokes are not drawn (with the wave 2 gradient item). — **open: `🖼️scene-nodes-and-image-upload/🦀️.rs:242-246`**

## Wave 2: drawing model cannot carry gradients, clips, dashes, caps, joins (read, not run)

- `DrawStyle` (`…/🖊️drawing/🧬️schema/📸️snapshot/🦀️.rs:99`) holds solid fill, solid stroke, stroke width and opacity only. — **fixed (live): the drawing model holds gradient, clip, dash, cap, join (`DrawPaint`, G2D `🚪️io/🦀️.rs:206-285`)**
- generation2d PNG, DXF and PDF go through `semio_drawing_from_scenes` (`G2D/🚪️io/🦀️.rs:184-219`): a gradient (or clip, dash, cap, join, uneven stroke) fails the whole export with "this format cannot carry …". No file, not silent, but English only. — **fixed (live): no whole-export failure; G2D `🚪️io/🦀️.rs:206-285`, losses become notices**
- SVG (editor command and composer) writes from the generation2d page and keeps them. — **holds (live)**
- Rule: every loss or refusal is reported to the user in English and German, never silent. Fix: extend the drawing model (schema, importers, serializers), then carry these per format. — **partial: losses are en/de notices (G2D `🚪️io/🦀️.rs:121`); mutation messages still English only (row 24)**

- DWG export writes arcs over 180 degrees as the short arc (`🖊️dwg/…/🧮️geometry/🦀️.rs:414`), a wrong result; open. — **fixed (live): `🖊️dwg/…/🧬️schema/🧮️geometry/🦀️.rs:453-461,603-608` uses `large_arc`**
- `✏️s/Cargo.lock` cannot be refreshed: `✏️s/🧪️tests/💡️declared-inference` asks for `…remodeling-model`, the package there is `…remodeling-schema` (not 2D). — **fixed (live) for the named mismatch: the package is `…-remodeling-model` again; lock refresh itself not run**

- DWG import does not read `3DFACE`, so a filled shape with a fully transparent stroke is lost on a DWG round trip (open). — **fixed (live): semio DWG deserializer `🖊️dwg/🔖️ac1024/✳️any/🦀️.rs:50-91`**

## Open after patch 01 review
- DXF/DWG import: stroked outlines come back as black fills; a y-down page DWG can shift vertically on import. — **partial: DXF keeps strokes as strokes (queued `18-dxf-import.patch`), DWG styles lines as stroke (`…/dwg/…/🦀️.rs:64-80`); the y-down page DWG shift was not verified**
- `replace-fill` on a gradient style is refused by patch 01 (undo could not restore the gradient): a capability gap to close by carrying the gradient in the mutation inverse. — **fixed (live): the mutation carries `new_gradient` (`🪣replace-fill/🔺️diff/🦀️.rs`)**

## Open after patch 13 (second read)
- Top level: setting a parameter on a slider or note is refused, though it works inside a cluster. — **fixed (queued: `b7-graph-authoring.patch`, `c-12`, `c-13`): `🫀️foundation/🕸️graph-authoring/🦀️.rs`:644-652**
- Reconnecting a wire onto ends another wire already joins does nothing and reports nothing. — **open: `🫀️foundation/🕸️graph-authoring/🦀️.rs`:556-558 returns false without a notice (queued tree)**
- Graph paste has no 2D copy command and is capped at 8192 bytes; graph batches have no progress or cancel inside them. — **partial (16 live, b7 queued): copy, cut, stepped paste with progress exist; copy/cut and pastes above 160 KiB have no progress or cancel**

## Open after patch 14 (scene read)
- A lost page reply leaves the preview on "reading" (no retry or timeout verified). — **fixed (live): 3 requests with deadlines, then a refusal (`🖍️drawing/📨️scene-pages/🦀️.rs:31,447-510`)**
- Old `readText` path not yet deleted (about 37 files; own patch after a compile check). — **fixed (queued: `99-remove-readtext.patch`); the live tree still has it**
- Some existing tests (`📤️svg-file` exports, preview-eval invocation lists) need adapting after apply. — **not verified (no test run)**

## Open after patches 16/17
- Paste inside a cluster lands at the top level; cluster selections may be dropped by the framework (copy/cut reports empty). — **partial: paste into the open cluster fixed (queued: `b7-graph-authoring.patch`); copy/cut of `cluster::inner` selections still untraced**
- DXF import drops blocks, colours, splines and ellipses (second read of 17 is addressing sizes and curves). — **fixed (queued: `18-dxf-import.patch`); left: DIMENSION, LEADER, POINT, 3DFACE, polyface meshes, line types (`18-notes.md`)**

## Found while writing journeys (patch 19)
- A single drawing wired directly into a list input is refused; it works only through `list.pack` (product gap). — **fixed (queued: flow `05-list-input-rule.patch`)**
- Journeys cannot cover pointer drags or DWG/PDF import; identity and paint operators are checked by node result, not pixels. — **open**

- gis and raster composers swallow import errors and report "no known read dialect" (seen in b5 read; open). — **open: gis `🚪️io/🦀️.rs:92`, raster `🎹️derived-composition-and-registry/🦀️.rs:114`**
