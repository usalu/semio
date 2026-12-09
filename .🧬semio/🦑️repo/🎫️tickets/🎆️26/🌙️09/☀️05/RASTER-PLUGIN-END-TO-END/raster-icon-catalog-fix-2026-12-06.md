# Raster Icon Catalog Fix (2026-12-06)

## Findings
- Generator: `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts` (published by `🏗️builder/📦️publication/🟦️.ts`, run by `@semio-tech/assets:build`). Sources are emoji-named SVGs under `🔣️icons/<category>/`; the generator emits TS, C#, Python, Rust (`IconName` enum + SVG copies) and the shortcode/runtime icon pack. `🔣️shortcodes.json` carries a `catalog` snapshot that must match the sorted ids.
- The Raster sources no longer reference `circle-dashed` or `wand-sparkles` (ellipse select uses `circle`, wand uses `magnet`); all Raster ids (image, focus, raster, square-dashed, pipette, pencil, paintbrush, paint-bucket, mouse-pointer-2, magnet, lasso, eye, eraser, circle, scan, folder, sliders-horizontal, play, file) already existed.
- Audit of all plugins under `✏️s/🔌️plugins/` (script `icon-audit.py`, non-test files, lucide aliases of the UI resolver honoured) found 39 further undefined ids in use.

## Changes
- Added 41 SVG sources through the generator input (`circle-dashed`, `wand-sparkles` plus the 39 used ids: activity, anchor, archive, battery, bim-plan, bim-world, binary, box-select, cable, check-circle, clipboard-check, cloud-sun, cube, drawing, file-diff, flag, frame, generation2d, git-commit-horizontal, grid-2x2, grip-lines, layout-panel-top, map-pin, package, panels-top-left, pin, playground, presentation, refresh, remodeling-app, remodeling-model, scale, scan-search, sofa, spline, table, target, text, thermometer).
- Updated `🔣️shortcodes.json` catalog snapshot, then regenerated every language output (TS/C#/Py/Rust, icon_svgs, shortcodes, digest, README) with `publishAssetArtifacts()` (`publish-icons.ts`, run via `repo`).
- Left alone: non-icon matches (`change-*-icon` grammar tokens, `shooting-icon` constant, PDF annotation names) and process3d sample machine icons (`drill`, `saw`, `deep-tool`).

## Verification
- `checkAssetArtifacts()` (all outputs in sync, membership, snapshot parity): ok. Re-audit: no remaining undefined plugin icon ids except the exclusions above.
- `repo run @semio-tech/assets:build` and `repo test-file` could not start: the repo toolchain was broken by concurrent edits (`memorySafetyActiveV1` export missing; sealed front door exit 75). Tests not run.
