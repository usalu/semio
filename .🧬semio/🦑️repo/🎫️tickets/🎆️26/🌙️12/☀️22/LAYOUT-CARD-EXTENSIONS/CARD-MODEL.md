# Model card (`model`)

Folder: `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🧊️model`.
Registered in the layout `Cargo.toml` members, the registry `Cargo.toml` and the registry row.

## What it does

| Field | Values (default) |
|---|---|
| `projection` | orthographic, perspective (orthographic; vertical opening 30°) |
| `yaw`, `pitch`, `roll` | -360..360 (35, 25, 0) |
| `zoom` | 0.05..20 (1) |
| `style` | shaded, lines, shaded-lines (shaded-lines) |
| `color`, `lineColor` | (#cbd5e1ff, #0f172aff) |
| `lineWidth` | 0..100 (1) |
| `creaseAngle` | 0..180° (30) |
| `background` | (#ffffff00) |

- Camera: model Y-up, turned about the centre of its bounds and framed by its bounding sphere, so it keeps its size while orbiting.
- Lines: boundary, crease and silhouette edges, winding independent. Hidden-line removal is analytic (the exact interval
  each nearer triangle covers), so the output is straight vector paths.
- Shading: software z-buffer, 2×2 samples, smoothed within the crease angle, two-sided. At most 2^19 pixels in a preview
  and 2^21 in an export. The picture is one `CardImage`; lines and background stay vector.
- Turns: decode, project, coarse shaded partial, full shading, edges, hidden lines with partials.
- No asset draws a unit cube. Damaged, empty, unsupported or oversized (over 1,000,000 triangles) files are `Refused`, in English and German.
- Formats: OBJ, STL (ascii, binary), PLY (ascii, little and big endian), GLB and glTF with embedded data.

## Reuse decision

The stdio decoders and `semio-framework-mesh-engine` pull in the kernel, plugin, replication or job crates, so the card has
its own std-only decoders (`📥️decode`). No runtime dependency beyond the card contract.

## Tested (26-12-22, macOS arm64)

| What | Result |
|---|---|
| `card-tests.sh 🧊️model`: contract tests | 6 passed |
| `card-tests.sh 🧊️model`: model tests (laws on 13 cases, cube edge counts 9/7/4, camera closed forms, isometric hexagon, exact cuts, concave face, partials, pixel bound, refused files, 1400 damaged inputs without panic) | 12 passed |
| `bun test 🧊️model/🧪️tests/🟦️.ts`: three.js loaders, cameras and ray caster on the 13 cases (drawn lines lie on visible mesh edges, visible sharp edges are drawn, coverage and outline agree) | 13 passed |
| Registry test built with `rustc` (image and vector left out of that build) | 1 passed |
| Model crate and tests built with `rustc -D warnings` | clean |
| All 13 SVGs viewed as one sheet (`card-model-sheet.ts`) | correct |

Speed (`card-model-bench.rs`, `rustc -O`, 960×720 preview, STL torus):

| Mesh | First partial | Finished | Longest turn (256 units) |
|---|---|---|---|
| 10k, shaded with lines | 5 ms | 28 ms | 5.4 ms |
| 100k, shaded with lines | 14 ms | 56 ms | 4.2 ms |
| 500k, shaded with lines | 84 ms | 212 ms | 7.6 ms |
| 100k noisy (nearly every edge is a crease) | 15 ms | 283 ms | 4.8 ms |

## Not tested

- No `cargo` build or clippy with the workspace lints. `repo cargo` waited over 10 minutes for disk room for a new lane
  (blocker `g1-m17-332`), and the compiler guard refuses plain cargo.
- Inside the host: canvas preview and PDF, SVG, PNG, DXF and DWG export of a model card.
- Windows and Linux. Meshes near the 1,000,000 triangle limit. Models from real authoring tools.

## Limits

- No up-axis field: a Z-up STL or PLY has to be turned with `pitch`.
- Vertices are welded only when exactly equal; a mesh with nearly equal copies shows extra boundary lines.
- No lines where two bodies pass through each other. No materials or textures.
- glTF with external buffers, sparse accessors or mesh compression is refused.
- The glTF JSON and its base64 data are read in the first call, not in turns.
- A tessellated torus shows short tails at the ends of its inner outline; they are real visible silhouette edges.

## For the coordinator

- `🃏️card/🧪️tests/🟦️.ts` "two renderers agree" fails for every SVG with an `<image>` (also reported by the image session):
  `@napi-rs/canvas` paints nothing for a data-URL image, with `href` or `xlink:href` (`card-model-skia-probe.ts`). Skip such files
  or use another second renderer. The line-only model SVGs agree within 0.002.
