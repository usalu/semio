# ☀️ Sun study wiring and translucent glazing (private copy `~/.frz/features1223`, uncompiled)

`A` = the `✳️any` subset of the copy. Nothing was compiled or run; only `python3 -I` checks, a JSON parse and the source-closure size measure ran.

## Glazing
- `Material` has no opacity or transparency field. The schema does have `MaterialCategory::Glass`, so `group_color` (`A/🖌️render/🧊️world`) gives such a material alpha 0.35, the value already used for unnamed glazing. Other materials stay at 1.0.
- The shell already splits translucent vertex colours into a blended draw group (`World3dHost/🎨️mesh-render/🪟️surface-look`, read only).
- The glTF export used its own `GLASS_ALPHA` 0.35; removed, it now takes the alpha of `group_color`.

## Sun study (editor 3D world window)
- The live `☀️sun` folder was copied over the copy's older one, added to the model workspace members and as a dependency of `…-tests-5` (the render crate). Nothing added to the `-bim` crate.
- `render/world`: `sun_config` (→ `WorldSunConfig`), `sun_offset`, `sun_date`, `sun_month_day`. The site is that of the first building, else the first site; latitude, longitude, `true_north` are used. Off, no site, out of range or sun below the horizon keeps `WorldSunConfig::default()`.
- Window config: `sun_enabled`, `sun_date`, `sun_minutes`, `sun_utc_offset` (empty = whole hour from the longitude), with `🔗️.graphql`, `🛰️.proto`, `🔣️.json`, `🟦️.ts` and the codec test value.
- `setView` fields: `sun_enabled`, `sun_date` (ISO), `sun_month`, `sun_day`, `sun_time` (minutes), `sun_utc_offset` (minutes, empty = automatic). No new command or registry row.
- Window measures: group "Sun study" with toggle, month, day, time slider (15 min, clock in the label), offset; labels en/de.
- Changes of the study do not rebuild the structural or envelope overlays.

## Tests (not run)
- `🖌️render/🧊️world/🧪️tests/🐍️.py` writes `🧫️fixtures/☀️sun/🔣️.json` (Astronomical Almanac formulae; `--check` passes). Zurich, 21 June 2026, 06:00 UTC: world azimuth 10.86, elevation 22.38 (the sun crate's table: 10.86, 22.39).
- Unit tests in the world render test file: the fixture cases, month/day clamping, a glass material.

## Sizes (bytes / lines)
tests-5 116,594 / 1,971; dispatch-context 218,462 / 3,711; window-config 6,797 / 129; world window 39,264 / 637. All within limits.

## Deviations and open
- Month and day are two number entries: window measures have no date or text field. The year is changed only through `setView sun_date`.
- Not done: the viewer window (would need new view commands), sun path and ground-shadow drawing, the plan diagram, a `setView` test for the `sun_*` fields, a TypeScript counterpart of the fixture test.
- The registry rows' `sun_path` and `sun_shadows` settings were left out, since nothing draws them yet.
- The rows say BIM meshes get no GPU shadows from the shell (only GLB surfaces do), so expect a directional light without cast shadows.
