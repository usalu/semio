# 🧾 Styled volumes: viewer report

Root `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, React target `R` = `S/🎯️targets/⚛️react`. Written against the contract names; the engine (`ModelOptions.style`, `styling`, styled names) had **not landed** when this was written (see Reconcile).

## Built

| Area | File | Change |
|---|---|---|
| Model request | `R/🔨️modules/🧊️spatial/🟦️.ts` | `SpatialRequest.style` (required) and `styling?`; `modelKey` contains the style. |
| Prepare | `R/…/🧊️spatial/🏭️prepare/🟦️.ts` | `analyticOptionsOf` carries `style` and `styling` into `modelOfAsset` options (so GLB/FBX/model/ZIP exports get them too). |
| Stage, figure, element | `🧊️spatial/⚛️figure`, `🧍️figure`, `🧩️element` | `style`/`styling` props reach `ModelStage`; `UNSET` resets `styling`; element stays realistic (no `style` attribute). |
| Viewer | `🎛️viewer/🟦️.tsx` | 3D model gets `styles.drawn` + `styling`; the "stays realistic" note is removed; `useStyles` takes `viewpoint`/`layout` so the select knows the model and axonometric need volumes. Thermal/forces/moments keep their `analytic` disabling. |
| Style rules | `🎭️styles/🟦️.ts` | `isSolid` (axonometric, model), `volumeScalesOf`, reason `{ why: "volume", scales }` when the rendition has no `volumes[scale]` (never substituted). Planar viewpoints unchanged. |
| Downloads | `📤️downloads/🟦️.ts`, `🧊️spatial/📤️exports` | 3D request carries `style`/`styling`; `spatialFilename(…, style)` passes the style to the library name functions. |
| 3D playground | `💾️persistence`, `🗺️routing`, `🧪️playground/🟦️.tsx`, `🧊️model/🟦️.tsx`, `📚️catalog/🟦️.ts` | `Playground.style` (persisted, sanitized, event `playground-configured`), address `st=` with problem report for unknown ids, style `Segmented` on the 3D tab with per-style reasons, `usePlacedStyleLoading` (progress/cancel/retry) for all placed assets, `ModelPlayground` takes `style` + `stylings` per asset; placements without a styled model at the scale are drawn realistic with a visible count note. |
| i18n | `🌐️i18n/…/🎭️style.ts`, `🧪️playground.ts` | removed `style.model`; added `style.reason.volume`, `playground.styleFallback`; `style.help` mentions the 3D model; en and de key for key. |
| Tests | `R/🧪️tests/🎭️style-model/` (`🥒️.feature`, `🟦️.tsx`) | volume reasons, viewer at `vp=model`/axonometric/elevation/thermal (en+de), model key/options/names, playground address+storage+event, and one real handcrafted catalog model (street-lamp, aquarell, 1:50) prepared, exported as GLB, validated with the Khronos validator and loaded in three.js. Existing tests got `style: "realistic"` where they build requests or playgrounds. |

Compare panes are planar-only, so the volume rule does not apply there; their style select is unchanged.

## Results (after the engine landed)

- The real API matched the names I had used (`StyleOptions`, `glbName(asset, pose, style)`, `fbxName(…, view, style)`, `modelName(…, id, style)`, `zipName(asset, style)`); no viewer code had to change, the styled name is the last word before the extension and realistic is unchanged, which is what `🎭️style-model` asserts.
- `repo test-file`: `🎭️style-model` 15/15 (including the real street-lamp aquarell GLB with the Khronos validator and three.js), `🎭️style-select`, `🧊️model-view`, `🎞️playground-timeline`, `🗺️address-roundtrip` all pass.
- Typecheck: the earlier engine-dependent errors cleared on the first run after the engine landed; the later re-runs of `repo typecheck` hit the 600 s limit on the loaded host ; the final run (viewer, playground, style-model test) has no error in touched files, only the pre-existing `gltf-validator` types gap and two `operationRevealDelay` errors in the framework UI i18n (not mine).
- Dev server (localhost:6072, HMR), browser tools:
  - `standing-adult`, `vp=model`, scale 50: goofy, aquarell, manga, futuristic and retro each show their own handcrafted body (goofy rubber-hose clown, futuristic glowing robot, aquarell washes, manga ink, retro flat colours); the default clip animates; no console errors.
  - `vp=axonometric&st=goofy`: styled isometric drawing with the style outline.
  - `city-car` manga at 1:50: styled model.
  - Scale 1:100 with goofy at the model: the Goofy option is disabled with "The Goofy 3D model and axonometric drawing are handcrafted for 1:50, not for 1:100." and realistic stays checked.
  - 3D playground with `st=retro`: the linked composition places the retro-styled standing adult on the floor, clip playing.
