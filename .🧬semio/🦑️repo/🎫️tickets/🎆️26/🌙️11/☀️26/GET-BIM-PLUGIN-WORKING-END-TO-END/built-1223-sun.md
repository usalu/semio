# ☀️ Item 23: sun position, sun path and shadows (2026-12-23, uncompiled)

## Built
New crate `semio-s-artifact-bim-model-sun` in `A/🧬️schema/💡️inferences/☀️sun` (std only, no dependencies):
- `🦀️.rs`: `Location`, `Date`, `Setting`, `position` (NOAA equations, refraction), `solar_day` (noon, sunrise, sunset, polar day and night), `nominal_utc_offset`, `sky_vector`, `world_sun_angles`.
- `🛤️path/🦀️.rs`: `PathJob` (12 month curves on the 21st, 24 hour curves every 5 days), stereographic, equidistant and orthographic plan projections, 3D dome points, cardinal letters en/de.
- `🌑️shadows/🦀️.rs`: `Casting` of prisms (holes allowed) and closed triangle meshes, `UnionJob` giving disjoint trapezoids. Both jobs step in chunks, report progress and are cancelled by dropping them.
- `🔣️.json` schema, `📦️packages/🦀️rust`, unit tests, fixtures, `🐍️.py` oracle.

## Schema data used
`Site` has `latitude`, `longitude`, `elevation`, `true_north` (radians), `boundary`; `set-site` patches them. No time zone is stored, so the UTC offset (daylight saving included) is part of the view setting. No schema change.

## Oracle
pvlib, astral, numpy and shapely are not installed. `🐍️.py` (`python3 -I`, `--check` passes) derives:
- positions from the Astronomical Almanac formulae with sidereal time, day events by bisection;
- one published case, NREL TP-560-34302 (SPA). Its values were entered from memory, not from the document. Its sunset (17:20:19) is that of 16 October local and is tested on that date;
- shadow areas and probe points from the ray-through-prism definition on a jittered 5 cm grid.

A throwaway Python port of the crate's position, day and union code agreed: positions within 0.0075°, all probes of the four shadow cases, areas within 0.1%. The Rust itself has not been compiled or run.

## Open
- All wiring is in `registry-rows-1223.md` (item 23): workspace member, window config, command, texts, 3D and plan drawing, jobs.
- 3D: the World3d host applies the light direction, but only GLB surfaces set `castShadow`/`receiveShadow`, so BIM meshes get no GPU shadows. The rows draw the computed ground polygons instead.
- No TypeScript counterpart of the crate yet.
- The ground is one horizontal plane; shadows on roofs and facades are not computed.
- The union tests all edge pairs (quadratic). It is chunked, but large models should cast only the solids above ground that are visible.

## Addendum: `WorldSunConfig` angles (bim-features, uncompiled)

`world_sun_angles(&SunPosition, true_north) -> (azimuth, elevation)` replaces `light_angles`; the azimuth is now in `0..360`. The crate does not depend on the framework.

- Convention, read in `WorldSunConfig` / `world3d_scene` (`window-kits/🌍️world3d/☀️sun`) and the host's `sunPositionFromAzimuthElevation` and `world3dLightRigV1`: azimuth 0 = +X, counter-clockwise, Z up; no key light at elevation <= 0.
- `Site.true_north`: radians counter-clockwise from +y to true north (the IFC export writes `[-sin, cos]`). Hence `azimuth = 90 - compass + true_north` (degrees), elevation = apparent altitude.
- Test `world_sun_angles_and_shadows_match_the_spreadsheet`; shadow direction taken from `Casting::cast` of a point 1 m above the ground.
- Fixture section `world`, written by `🐍️.py`. Expected values: astral and pvlib are not installed, so the NOAA calculation spreadsheet cell formulae are re-implemented in that script (`python3 -I`, `--check` passes). The formulae were written from memory, not from the downloaded sheet, and are the same NOAA method as the crate; the script also checks them against its Astronomical Almanac formulae (within 0.05°). The other fixture sections are unchanged.

Zurich (47.3769 N, 8.5417 E), 21 June 2026. Solar noon is 687.653 min = 11:27:39 UTC.

| UTC | compass azimuth | elevation | world azimuth, north 0° | shadow (x, y), north 0° | world azimuth, north 30° | shadow (x, y), north 30° |
|---|---|---|---|---|---|---|
| 11:27:39 | 180.00 | 66.07 | 270.00 | (0.000, 1.000) | 300.00 | (-0.500, 0.866) |
| 06:00 | 79.14 | 22.39 | 10.86 | (-0.982, -0.188) | 40.86 | (-0.756, -0.654) |
| 12:30 | 212.91 | 63.02 | 237.09 | (0.543, 0.840) | 267.09 | (0.051, 0.999) |
| 00:00 | 7.86 | -18.79 | 82.14 | none | 112.14 | none |

At 12:30 UTC the sun is already south-south-west and the shadow points north-north-east. At 06:00 UTC the sun is 11° north of east, so the shadow points west and slightly south.
