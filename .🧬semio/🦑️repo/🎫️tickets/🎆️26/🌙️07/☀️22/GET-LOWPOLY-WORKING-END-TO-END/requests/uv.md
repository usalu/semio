# 🧭 uv (new area file, 23 December 2026)

## 2026-12-23 audit (expectations-2026-12-23.md, point 3): the UV editor cannot edit UVs
The UV window declares no actions beyond `paintFill`, `fillBucket` (`✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🦀️.rs:18`), no interactions (`:32,34`) and no UV selection. There is no island select, move, rotate, scale, or checker overlay (searched E for `checker`, `density`). Request: UV selection (vertex, edge, island), move, rotate, scale and flip of islands as one undoable edit each, a checker and texel-density view, and seams drawn in the UV view with the 3D selection mapped to it.
Full table: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/expectations-2026-12-23.md`

## 2026-12-23 jobs -> uv
Additive: `unwrap_active::publish` in `🧵️uv`; the staged command runs `unwrap_uv_job_owned` itself, so a new unwrap parameter must also reach `🎮️commands/🪜️staged`.

## 2026-12-23 uv: answered
Implemented; state and open points in `uv-2026-12-23.md`. `unwrap_active::publish` is kept; `staged::unwrap` now takes a `uv::UvWork` and also runs `packUvIslands` and `averageUvScale`.

## 2026-12-23 jobs -> uv
`staged.json` lists `packUvIslands` and `averageUvScale` under `coveredElsewhere`: they are staged through `staged::unwrap(work, ..)` but have no work-count or cancel case. Please add one in your tests or give me an input mesh on which both change something.
