# Ghent fan and field maple

The five-module fan moves 2.25 m along the same lawn strip to (5.25, −8.8). It keeps the same spread, tilt, mounts and mast, with all four maples and the roof football pitch in place. The earlier Ghent results in roof-daylight-audit.md describe the previous mast at (3, −8.8).

## Exposure

[Scenario](ghent-fan.json) and [Three.js check](ghent-fan.ts) compare mast X values 3, 4.5, 5, 5.25, 5.4 and 5.5 m, then the actual mast. The check offsets rays relative to the stationary site while preserving the relationships within the fan. It uses the 1∶50 posed mesh with seasonal planting and landscape, counting any opaque or transparent interception for front-facing modules on the 4 × 4 grid per panel. The hours are local on the 21st of March and June 2026, plus December noon. Run with repo tools exec --light bun -- followed by the script path.

| Local hour | March hits before → after | June hits before → after |
| --- | --- | --- |
| 09 | 19 → 16 | 39 → 29 |
| 10 | 11 → 1 | 18 → 0 |
| 11 | 0 → 0 | 4 → 0 |
| 12 through 15 | 0 → 0 | 0 → 0 |
| 16 | 1 → 1 | 0 → 0 |

December noon stayed clear. The selected position was the shortest tested move clearing all tree hits at 10 in March and June. At 09 in June the 4.5 m position gave four fewer hits than the selected position, at the cost of three more at 10 in March. None of the sampled hours worsened relative to the original. These snapshots retain early shade and cannot quantify annual production.

The original 10 o’clock crown hits reproduced in run 20261230T082559237Z-3013-5ntyjb. The new scenario failed before the edit in 20261230T082752569Z-21635-2qwqgm and passed after in 20261230T082804729Z-24098-nq3i8j. The original roof-daylight-audit.ts on corner-football in 20261230T082821880Z-26891-5yoafi independently confirmed the single March 10 interception was panel 1 shading panel 0. No June 10 rays were blocked. Each window had 80 front-facing samples.

## Clearance and outlook

The corner-football case of context-ground.test.ts passed all 56 assertions in 20261230T082817880Z-26238-htghr6. The fan retains 0.23063 m to the verge and 1.06003 m from mast to terrace. The closest of 652 summer planting solids is 2.17892 m from the mounting assembly by bounding boxes. The lawn support tests passed. In context-rays.ts run 20261230T082812498Z-25314-a4oad8 all 15 forward samples at the east loggia still reached the meadow first. Checks used geometry only. No new media were rendered.

The repositioned fan was then inspected in the native 1:500 June 10:00 parcel and site plan from `20261230T082859438Z-33400-zyoe8t`. All five modules are legible, with a clear interval from the nearest maple and planting bed. The ground arrival and rooftop football figure remain visible, and the plan keys are legible. The comparison and both render outputs were removed after review.

## Plan marker

The 1∶500 projection check caught the street-corner bed’s C ring touching pv-fan-0. Its planting record now uses the far end of that same bed. The ring centre moved from (6.78, −10) to (22.22, −10), leaving 0.32 m between the 0.9 m ring and the bed end. Only labelAt changed. The same context-projections checks passed on both subject and oracle with deep equality across the eight sites in 20261230T083116439Z-55530-4h9w4u. The Ghent ground test repeated all 56 assertions in 20261230T083123207Z-56704-g8s5nj with identical clearance values.

Follow-up visual review of the revised C label used the native 1:500 plan in `20261230T083158875Z-62532-9pouql`. The label sits beyond the right end of bed C, clearly separated from the five module footprints at the left. The view was removed after inspection.
