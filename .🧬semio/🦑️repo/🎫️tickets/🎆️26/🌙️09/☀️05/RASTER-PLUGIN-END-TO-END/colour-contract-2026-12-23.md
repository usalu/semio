# Colour and retouch: contract between the agents (2026-12-23)

`P` = `🧰️framework/🔨️modules/🔲️pixels`, `X` as in `implementer-brief.md`. Background: `notes-colour-and-retouch-2026-12-22.md` (Part 2). Rules: `implementer-brief.md` and `implementer-brief-3.md`, but **no agent runs cargo**; the session builds. Other sessions (geometry, content, build) edit this checkout at the same time.

## Names (fixed, use exactly these)

- Compositor: `RasterStackContent::Effect(semio_framework_pixels_adjust::Effect)` and `CompositeContent::Effect(Effect)`, next to the existing brightness/contrast variants. Applied like an adjustment: round to bytes, `Kernel::apply` at canvas x and y, mixed by layer opacity.
- Parser, the only one, in `X/🧬️schema`: `effect_from_params(kind: &str, params) -> Result<Effect, &'static str>` (the error is the offending field name).
- Kinds: `brightnessContrast` (unchanged), `levels`, `curves`, `hueSaturation`, `colorBalance`, `threshold`, `posterize`, `noise`.
- Params (every number is an integer):

| kind | params, with identity default |
|---|---|
| levels | `channel` "rgb" (also "red", "green", "blue"), `inputBlack` 0, `inputWhite` 255, `gamma` 100 (hundredths, 10..999), `outputBlack` 0, `outputWhite` 255 |
| curves | `channel` "rgb", `points` [[0,0],[255,255]] (2..16, inputs increasing) |
| hueSaturation | `hue` 0 (-180..180), `saturation` 0, `lightness` 0 (-100..100) |
| colorBalance | `shadows`, `midtones`, `highlights` [0,0,0] (-100..100), `preserveLuminosity` true |
| threshold | `level` 128 (0..255) |
| posterize | `levels` 4 (2..256; default is not identity) |
| noise | `seed` 1, `amount` 0, `distribution` "uniform" (or "gaussian"), `monochrome` false |

- Destructive filter: `ApplyFilter {layerId, filter, params, selection}`. `filter` is one of the kinds above except `brightnessContrast`, or an existing name (`brightness`, `contrast`, `saturation`, `gamma`, `blur`, `sharpen`, `invert`, `grayscale`, `clear`, `flipHorizontal`, `flipVertical`); those with an amount carry `params: {"amount": n}`. `threshold` and `posterize` take the integer params above and run the adjust kernel.
- Mutation `gradient-fill {layerId, gradient:{shape:"linear"|"radial", start:[x,y], end:[x,y], stops:[{at, color:[r,g,b,a]}], dither, opacity}, selection}`; command `paintGradient`; tool `paintGradient`. Coordinates are layer pixels in the units `Effect::Gradient` uses.
- Mutation `retouch-stroke {layerId, retouch:{kind:"clone"|"heal"|"smudge"|"dodge"|"burn", offset:[dx,dy], range:"shadows"|"midtones"|"highlights"|"all"}, stroke:{points:[[x,y]], size, hardness, strength}, selection}` (points and size in 1/16 pixel); command `retouchStroke`; tools `retouchClone`, `retouchHeal`, `retouchSmudge`, `retouchDodge`, `retouchBurn`.
- Kernel: `Retouch::Heal { offset: [i32; 2] }` in `semio-framework-pixels-adjust`.
- Pencil: tool `paintPencil`; a `PaintStroke` with a new field `hard: bool` (no antialiasing, full coverage).
- Mask target: every stroke tool and the gradient honour it where the brush does today; where a tool has no meaning on a mask (colour-only), refuse with a localized notice. Locked layers refuse.
- Clone and heal source point: local ephemeral state, never persisted; only the offset enters the mutation.

## Limits
`raster-model` is about 234 KB of 262 KB and `editor-commands` about 244 KB. Substantial new code goes into a new crate (see `implementer-brief.md`), not into these.

## Shared registries
The files listed in `implementer-brief-3.md`. Claim with `mcp__repo__claim_add` right before an edit, make a small exact edit, `claim_release` at once. When you add an enum variant or field, add every match arm and initializer in the same batch so the tree keeps compiling.

## Report
Append to `notes-colour-phase3-2026-12-23.md` under a heading with your slice name: files changed, TypeScript tests run with real results, what is not verified, what you need from another slice.
