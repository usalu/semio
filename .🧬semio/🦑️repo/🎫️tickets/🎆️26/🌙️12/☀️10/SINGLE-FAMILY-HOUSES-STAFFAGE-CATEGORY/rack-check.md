# Roof rack exposure

The [test cases](rack-check.json) and [Three.js probe](rack-check.ts) cover Courtyard, Garden and Slope Cantilever in Douro. Run from the repository root with `repo tools exec --light bun -- '<ticket>/rack-check.ts'`. The initial failing run 20261230T075444832Z-93817-cxzszo repeated each opaque ray twice. The table counts each ray once. Final run 20261230T075629873Z-11977-ttdcki passed.

All 121 modules retain 12° geographic south tilt, the original face dimensions and thickness, and 0.32 m mounting height. Courtyard turns three fields by 90° in plan so the shorter edge faces the noon sun. Garden spreads the columns and moves the north group away from the outlet. Douro widens column pitch on both levels and arranges the lower array in four rows of three beyond the rooflight kerb. The probe checks the full thickness against rectangular subsets of the roof finishes, projected face vertices against plan outlines, and mounting endpoints against the roof and panel center. The smaller of vertical and horizontal clearances to the tested bounds was 161 mm at Courtyard, 76 mm at Garden and 96 mm at Douro. Garden's projected panel boxes cleared the two outlet rims by at least 375 mm.

Each cell gives blocked samples before → after, with 30 interior rays per module through the posed 1:50 body. Dates are the 21st in 2026 in local civil time. All materials including glass block rays. The front incidence cosine is unchanged because only the in-plane layouts changed.

| Roof | March 12 | March 15 | June 10 | June 12 | June 15 | December 12 | Front incidence range |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Courtyard, 46 | 160 → 0 | 164 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 334 → 91 | 0.557–0.950 |
| Garden, 39 | 60 → 0 | 100 → 0 | 48 → 0 | 0 → 0 | 0 → 0 | 360 → 317 | 0.438–0.914 |
| Douro, 36 | 120 → 0 | 120 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 153 → 84 | 0.601–0.937 |

At December noon 17 Courtyard, all 39 Garden and 21 Douro modules have some sampled obstruction. Examples include the balcony guards, Garden's wing and parapet, and neighboring Douro panels. Discrete geometric samples do not establish continuous clearance, annual output, structural suitability or code compliance.
