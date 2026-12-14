# Audit: demand / energy-balance video (staffage, detail level, composition)

Clips under `🎓️teaching/🏛️architecture/⚡️energy/📊️demand/🎬️clip/`: `🔁️recap` (4 beats), `⚖️regulations` (4), `⚡️demand-power` (4), `🏭️primary-energy` (4), `🏷️certificate` (3), `♨️system-losses` (3 beats, `Beat2`..`Beat4`; Beat 1 is the shared `_plant` section used by 2 and 4), `🧪️practice` (3); `🗺️roadmap` is a title card. Checklist from PLAN.md section 3: (a) staffage scale, (b) construction fidelity, (c) staffage density, (d) composition. All 25 beats were rendered as full `-ql` videos before the changes and reviewed as contact sheets (one frame per 9 s); the changed beats were rendered again (contact sheets, `LAYOUT_CHECK=1` logs) and before/after frames were copied to `~/Desktop/semio-screenshots/demand/` (`<clip>_beatN_before.png` / `_after.png`).

Status: fixed = changed and verified in frames, open = noted with a concrete fix, n/a = chart or schematic by design.

## What was reused

`furnish`, `furnish_house`, `room_metre`, `house_section`/`detail_house_windows` (windows already full wall width: no defect found there), catalog casts `ventilation-furnishing-bookshelf`, `-sofa`, `ventilation-need-reader-upright`. No new shared code and no new casts. New small clip helpers: `_upstairs` (primary-energy), `_residents` (recap, practice), `_furniture` + `_left_note` (demand-power), `sofa` in `_plant` (system-losses), `upstairs` in `_stage` (regulations), `BarPulse` (regulations).

Finding that shapes the whole video: the house sections are not "too small" by choice; they are capped by the free band (SAFE_TOP 2.58 down to the formula panel at SAFE_BOTTOM_FORMULA -1.66 leaves 4.24 u; a house with roof is 3.64 u per unit of scale plus envelope margin). Recap Beat 1/4 formula, demand-power Beat 2 and regulations Beat 2 (chart beside the house) therefore cannot grow beyond about 1.0-1.05; the fix there is furnishing, not scale. Houses were enlarged only where the band allowed (primary energy, certificate Beat 3, recap Beat 4).

## Beat table

| Clip | Beat | Defect | Fix | Status |
| --- | --- | --- | --- | --- |
| recap | 1 Bilanzgrenze | House (0.9) already has desk, laptop, lamp, person, radiator; it spans the whole free band down to the formula panel (envelope top 2.4, panel top -1.5), so it cannot grow (a, c OK; d: left and right thirds only carry flow labels). | None. Fix note: a layout slot with the balance symbols on the left and right would use the sides. | n/a |
| recap | 2 Verlustseite | House section empty in both phases (flow drawing and the surface-by-surface walk) (c). | `_residents`: occupant and radiator downstairs, catalog bookshelf and reader upstairs, left of where the wall heat-loss paths enter (`x_r - 0.6`); faded in and out with the house. | fixed |
| recap | 3 Gewinnseite | House empty during the solar part; the rays land on both floors (c). | None: furniture would sit in the ray landing zones. Fix note: bookshelf at the right wall behind the last landing point. Internal-gains part is furnished (`_gains`). | open |
| recap | 4 WinterUndSommer | Final "same envelope, two numbers" house is small (0.9) and empty (c, d). | House 1.05 at (-1.4, -0.15) (envelope stays under SAFE_TOP), `_residents` added. | fixed |
| regulations | 1 GEG und Normen | Boxes and arrows. | None. | n/a |
| regulations | 2 Monatsbilanz | Upper storey empty (c); the pulses on the loss/benefit bars used `Indicate` (scales about the group centre), so the January and December bars dipped below the axis while pulsing (d: bars outside axes). House cannot grow (chart starts at x = -2.0). | `_stage` adds bookshelf and reader upstairs (shared with Beat 3 and 4; with the north window the shelf stands clear of the casement); `BarPulse` anchors the pulse at the bar baseline (7 call sites). | fixed |
| regulations | 3 Klimadaten | Same house stage; chart of the reference year. | Gets the upstairs furniture through `_stage`; verified frame (bookshelf clear of the north window). | fixed |
| regulations | 4 Gradtagszahl | Chart beat with a small house at the start; `θ_HG` label touches the y-axis tick `20`. | House gets the shared upstairs furniture. Label clash not fixed: move the label above the dotted line. | fixed (label open) |
| demand-power | 1 Leistung und Energie | Curve and battery. | None. | n/a |
| demand-power | 2 Normheizlast | House empty apart from the radiators under the windows; the right text column ran off the frame after widening and the left notes (`nur Verluste zählen`, sun and internal-gain labels) touched the wall and window (a, c, d). | Scale 1.0 at x = -2.25; `_furniture` (sofa downstairs, bookshelf and reader upstairs, left of the wall-path start); `_left_note` fits the left notes between SAFE_LEFT and the eave; the design-day note is scaled into SAFE_RIGHT; the "schematisch vereinfacht" note moved off the roof peak into the right column (two lines). | fixed |
| demand-power | 3 Jahresdauerlinie | Chart. | None. | n/a |
| demand-power | 4 RichtigAuslegen | Chart. | None. | n/a |
| primary-energy | 1 DreiBilanzgrenzen | House 0.75 in a mostly empty canvas, upper floor empty, person and radiator tiny (a, c, d). | Scale 0.95 on a lower ground line (G -1.15, HX 0.75, peak 2.18); `_furnish` now also stocks the upper storey (`_upstairs`: bookshelf and reader); persons re-spaced; `Anlagenverluste` label and arrow no longer touch (reported by `LAYOUT_CHECK`). | fixed |
| primary-energy | 2 Primaerenergiefaktor | Bar chart of the factors; the closing formula panel touches the last row's `erneuerbar` box. | None. Fix note: raise the rows by 0.2 u. | open |
| primary-energy | 3 Rechenbeispiel | Two houses 0.55 in the top-left of each half, upper floors empty (c). | Scale 0.62 (horizontal budget of bar, plant, meter fixes the maximum), `_upstairs` added, headers moved up to y 1.75. | fixed |
| primary-energy | 4 Referenzgebaeude | Reference-building beat: two houses 0.62 in a big empty canvas, upper floors empty, lone house after the comparison small (a, c, d). | Scale 0.8, ground line -0.9 (bars, labels and number rows follow `G4`), houses at -4.85 / -1.1 with a 0.4 u gap and the dimension arrow clear of the frame, `_upstairs`, `Anlage 1` chip clear of the reader, bar of the reference starts right of the reference house (`SHIFT4`). The red envelope outline (`_envelope`) hugs the new geometry. | fixed |
| certificate | 1 BedarfVsVerbrauch | Houses 0.8 with person, lamp, radiator, sleeper: furnished. | None. | n/a |
| certificate | 2 DieSkala | Class strip and pointers. | None. | n/a |
| certificate | 3 Pflichtangaben und Folgen | Comparison houses (0.85) and the old/new pair (0.55) empty, tiny (a, c, d); the `lesen` house (0.52) is tiny between the Q_h dotted lines. | `furnish_house` in the comparison pair; old/new pair at 0.85 (x = ±3.9, floor/badge/arrow re-spaced) with `furnish_house`. `lesen` house not touched (dotted lines and Q_h label are hard-coded to it): scale 0.52 → 0.7 and re-anchor the dotted lines. | fixed (lesen open) |
| system-losses | 2 UebergabeVerteilungSpeicherung | 5.4 m room with radiator and one person, 40 % of the floor empty (c). | Catalog sofa between the stream end and the occupant (`_plant`, also in Beat 4), faded in with the person. Floor-heating waves run behind it in the Fußbodenheizung step (acceptable). | fixed |
| system-losses | 3 Erzeugung | Boiler / heat pump (about 1 u) and stream bars on a ground line occupy the middle third; plant staffage is small in a big canvas (a, d). | None. Fix note: scale `fitted_staffage` plant boxes 1.4 and the stream length by the same factor (needs the `STAGE_*` constants in one place). | open |
| system-losses | 4 Anlagenaufwandszahl | Shared `_plant` section at the start, otherwise factor bars. | Sofa via `_plant`; bars n/a. | fixed |
| practice | 1 BerechnungVsAbrechnung | House 1.05 with person, radiator, thermometer, tap, sun and rays: furnished (c OK). | None. | n/a |
| practice | 2 HydraulischerAbgleich | Four empty 3.5 m rooms with a radiator only; lower half of the canvas empty (c). | `_residents`: bookshelf beside the radiator and an occupant (standing / talking) between it and the thermometer column in every room, at `room_metre(clear_h)`. | fixed |
| practice | 3 SerienAbschluss | Houses at 0.64 in a chain with meter and strip; small, only person and radiator. | None. Fix note: raise the chain scale to 0.8 once `STAGE_UNIT` and `X_*` are one table. | open |

## Checks run

* New language-agnostic test `🧪️tests/🛋️staffage-density/` (`🔣️.json` + `🐍️.py`, 10 tests). The catalog JSON is the independent oracle for furniture sizes (`heightM` / `widthM` of `bookshelf` and `three-seat-sofa`) and the seated reader's head height; drawn bounds are measured with numpy over the Manim points; checked: primary-energy `_upstairs` inside the upper storey at three scales; the reference beat's houses clear each other, the frame, the top limit and the bar; recap `_residents` left of the wall-path start at both scales; demand-power `_furniture` and `_left_note`; practice residents between radiator and thermometer inside each room; the system-losses sofa between radiator and occupant; `BarPulse` keeps the bar bottom at the baseline and scales the top by the factor (while plain `Indicate` demonstrably dips below it).
* Updated existing tests: demand-power `🌡️norm-thermos` (house centre -2.25), primary-energy `🐍️scale.py` stubs (`level_1`, `x_r` for the new upstairs), `🔣️staffage_only.json` declares the reader mirror in regulations, demand-power and primary-energy.
* Passing: all 🧪️tests under `🎬️clip` except the failures listed below; visuals `🐍️`, `scenes`, `sections`, `section_consumers`, `course_staffage`, `labels`, `transforms` all OK; `💨no-air-arrows` OK.
* `LAYOUT_CHECK=1` on all changed beats: only caption-fragment counts (math inside captions) and earlier-known items remain (recap Beat 4 `Q_c` on the dashed line, primary-energy `kWh`/note by 0.01 u, the `65 %` strike line that is intended).

## Failures that were present before this work and are not touched

* `🛡️guard`: `demand.recap.seasons.season-chip-to-summer` (2.0 vs 2.8 s) and `demand.regulations.balance.rest-shrinks-by-credit` (1.6 vs 2.2 s).
* primary-energy `🐍️scale.py::test_scene_separates_the_upstream_scale` (`_derrick` string).
* visuals `🐍️staffage_only.py` (mirror rule for system-losses and cooling internal-gains, `unit_block` / `_lattice` primitives, the stale "declared but not seen" entries), `🐍️integration.py` (caption fits of cooling and heat-flow beats, physics constructor bounds), `🐍️media_staffage.py` (missing `SEMIO_TEACHING_OUTPUT_ROOT`).
* Posters (`🖼️posters/`) were not regenerated (needs the `repo` render tool).
