# ✂️ l3: splits of the over-limit libraries

Only `/private/tmp/l3` edited. No cargo, no git. **Nothing Rust is compiled.** Limits: 262,144 bytes, 32 files, 4,000 active lines.

## Libraries that were over

A lib-only measurement of the 1,229 manifests reached from the raster component and the wgpu renderer component found three, not two.

| lib | before (bytes / lines) | after (bytes / lines) |
|---|---|---|
| `raster-editor` | 284,949 / 3,662 | 209,722 / 2,624 |
| `surface-paint` | 238,714 / 4,537 | 179,982 / 3,437 (86 % of lines) |
| `plugin-document-media` (257 bytes over) | 262,401 / 3,532 | 219,213 / 3,032 |

The measurement here gave 238,714 / 4,537 for `surface-paint`, not the 4,866 lines of step 4.

## New crates

| crate | folder | bytes / lines |
|---|---|---|
| `…-raster-editor-export-work` | `✏️editor/📤️export/🧵️work` | 21,833 / 291 |
| `…-raster-editor-store-preparation` | `✏️editor/📬️store-preparation` | 37,918 / 482 |
| `…-raster-editor-concurrency` (tests moved with it) | `✏️editor/🤝️concurrency` | 15,763 / 271 |
| `surface-paint-picking` (two `ScreenRect` tests moved) | `🎨️paint/🎯️picking` | 13,285 / 272 |
| `surface-paint-view-turn` | `🎨️paint/🧭️view-turn` | 8,818 / 187 |
| `surface-paint-view-aids` | `🎨️paint/🧭️view-aids` | 13,238 / 258 |
| `surface-paint-transform` | `🎨️paint/🕹️transform-tool` | 35,350 / 775 |
| `plugin-media-export` | `🔌️plugin/🎞️media/📤️export` | 25,392 / 254 |

## How

- **Editor:** plain module moves. `BASE64_INPUT_BYTES` and `pay_export_work` went with the export work, `RASTER_RETAINED_WORK_ITEMS` with the store preparation. `media_export` still re-exports `DocumentExport`, `ImageExportWork`, `BASE64_INPUT_BYTES`.
- **Surface paint:** the code was inherent `impl RasterHost`, so this is a refactor, not a move. The crates own the state and the logic; `RasterHost` keeps the same public methods as thin adapters in `🖥️raster-host/{🎯️picking,🧭️view-turn,🧭️view-aids,🕹️transform-tool}`. The transform tools work on a `TransformHost` trait. `surface-paint` no longer depends on `pixels-quick-mask`.
- **document-media:** `plugin-media-artifact` was an unused exact copy of `🛬️lifted/🧩️app` (only the include paths differed). The copy is deleted and document-media re-exports the artifact crate. The media export moved to `plugin-media-export`; callers name it directly. `original_worker_lifecycle` and `poll_step` became public.
- **Registered:** workspace members (and `exclude` for the plugin crate), raster `📜️script.ts`, surface `📜️script.ts`, `📋️build-owners.json`. The `⚠️turn` TypeScript law now reads the media export at its new path.

## Checks

- `verify-splits-2026-12-24.ts` (changed and new manifests): workspace membership, dependency paths and names, module and include closure, no cycle over 972 manifests. It ignores `cfg`, so it lists 17 names used only by test or feature code in `raster-editor` and `plugin`; none is a moved item or a new crate.
- All 5,741 `Cargo.toml` files and `📋️build-owners.json` parse.
- Closure law `🖨️raster/🧪️tests/📦️closure`: 1 pass.
- `⚠️turn` law: 8 pass, 1 fail (request fields of `📜️declaration/🎞️media`, a file not changed here).
- Retained-command `♻️frontier` law: fails on fixture-schema assertions and a publication-owner source line; none reads a file changed here. Neither failure was compared with a baseline run.
- Re-run scripts: `split-raster-editor-`, `split-surface-paint-tools-`, `split-surface-paint-transform-`, `split-plugin-document-media-2026-12-24.py` (in this order, each once, on the pre-split tree; the `quick-mask` manifest line, four restored document-media dependencies and the two script or test path edits were made after them).

## Unverified and open

- No compile: borrow checks and unused-import warnings of the refactored paint code and the plugin split are unchecked. The paint adapters and `🕹️transform-tool` are the riskiest part.
- `Cargo.lock` files lack the eight new crates.
- `surface-paint` **lib-test** is still over: 4,691 lines (+691). Not split, as instructed.
- The first closure-wide measurement peaked at about 1 GB, above the 300 MB rule; all later runs stayed near 210 MB.
- Close to a limit but not over, in the same closure (not touched): `editor-commands-2` 32/32 files, `stdio-pdf-native-save` 3,992 lines, `replication-history`, `plugin-decl-views` (260 k bytes), `os-channel` 3,943 lines, `store-engine` 257 k bytes, `raster-model` 254 k bytes.
