# Heating revision — solar-gains, internal-gains, calculation

Scratch renders: `/private/tmp/claude-501/-Users-niloufarghandehariyoon-Developer-semio/eabf3530-a6e9-4cf3-93ec-2a46b206f55e/scratchpad/heatC/` (`base/` = before, `s1..s5/` = iterations).
Screenshots: `~/Desktop/semio-screenshots/heating-revision/solar-internal-calculation/solar-gains/` (before_* / after_*).
Internal-gains and calculation have their own audits written by their agents: `HEATING-REVISION-internal-gains.md`, `HEATING-REVISION-calculation.md` in this folder.

Constraint found: the staffage exporter needs `repo tools exec bun`, which is unavailable here, so no new casts were added; every piece uses existing cached casts (bookshelf, winter radiator, winter lamp, winter people) or the shared visuals kit.

## solar-gains (`🎬️clip/☀️solar-gains/🐍️.py`)

| Beat | What was weak | What was done |
|---|---|---|
| Shared | Plain yellow disc as sun; no ground; ad-hoc labels | `_sun` now has corona + 12 ray ticks (`halo`, `ticks`, `disc`); `_ground` (soil band + line); `_tag`; theme colours only |
| 1 Verlust → Gewinn | Small house, no ground, loss arrows all equal, no numbers, rays unrelated to sun, no absorption/reflection | House scale 1.25 with ground; loss particle streams sized by sqrt(U·A·Δθ) per envelope part with W tags from the running-example table (Fenster 660, Wand 1 060, Dach 360, Boden 240; Σ ≈ 2 300 W); θe / θi tags; parallel beams from the sun (`_parallel_starts`), reflected grey rays and absorption ripples on roof/wall, transmitted rays with floor patches through the glass; stacked bar Q_S 3 000 + Q_i 2 000 kWh/a with brace Q_g that grows in narration order |
| 2 Bestrahlung / Fläche | Window diagram tiny in a big canvas | Wall 4.6×4.1 at s = 1.6, dimension arrows 1,2 m / 1,6 m with live `A = 1,2 m · 1,6 m = 1,92 m²`; frame detail (bead line, lever handle, glare); live `F_F = A_Glas/A = 1,34/1,92 = 0,70` while the frame bands grow; fully parallel beams; existing morph ids kept |
| 3 g-Wert | Glazing a thin slit, labels scattered | Full-size double glazing from `window_glyph` (wall 2.0, chambered rails, spacers) with 0.22 thick panes; ray refracted per Snell (n = 1,5) through both panes (`_refract`, `_glass_path`); ray widths ∝ power share; reflected / absorbed (panes turn red) / transmitted; stacked share bar 50 direct, 10 inward, 20 outward, 20 reflected with brace g⊥ = 0,60; ripples inward (small) and outward (large) |
| 4 Saisonale Winkel | Room small and bare, sun readout collided | s = 1.3 room, bookshelf + winter radiator staffage, ground, elevation arc and dashed sun line at the hub, overhang dimension 1,07 m, live sunlit-glass bar and percentage (9 % → 100 %), floor patch moves with the elevation |
| 5 Verschattung | Canopy decorative (F_S not derived), rays 41°, ground missing | Summer beams at 60° (shading case) and winter beams at 20°; canopy depth = `AWNING_DEPTH · metre` so the grazing ray cuts the glass at F_S = 0,81; blocked rays stop at the canopy, dashed shadow edge, sun glides to the low winter position; ground added; geometry and Raffstore metre unchanged (the panel in the last step limits the room to the free band) |
| 8 Hauptgleichung | Only formulas on an empty canvas | Waterfall of six columns: I_s·A 768 W, then ·g⊥ 461, ·F_F 323, ·F_W 290, ·F_S 232, ·F_C 232 W; lost parts as translucent caps in the factor colour, live W values, packets flow along the staircase, F_S / F_C columns ringed with the formula tokens |

## Tests

- `☀️solar-gains/🧪️tests` — new `SolarPhysicsTest` (17 tests green): loss W vs numpy sum and monotone radii, glass shares sum 1 and g = 0,6, Snell refraction, frame factor → glass area 1,344 m² (numpy), canopy depth → F_S 0,8 (numpy tan), waterfall running product (numpy cumprod), sun corona.
- Shared `🧪️architecture` heating tests: solar cases (`solarShade`, `solarSeason`) pass; remaining failures belong to the sibling clips being edited concurrently (internal-gains furniture, internal metre, calculation houses) and to the pre-existing micro-lattice case.
