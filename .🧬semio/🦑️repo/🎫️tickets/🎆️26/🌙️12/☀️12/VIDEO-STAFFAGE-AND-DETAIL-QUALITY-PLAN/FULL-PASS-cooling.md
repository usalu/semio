# Full pass: cooling (17 scenes in 6 clips)

Clips: `🎓️teaching/🏛️architecture/⚡️energy/❄️cooling/🎬️clip/`. Every scene rendered with `LAYOUT_CHECK=1` and looked at before the first change. "Caption has N lines" from the checker is a false positive of captions with formula symbols.

## Defects found and what was changed

| Scene | Was wrong | Now |
| --- | --- | --- |
| comparison 1 Winter | Two tiny watt cards with unreadable text; "0" of the internal gain before its block; leader of "Auslegungsheizlast" across the house. | One readable card "Person 120 W, Laptop 60 W"; number appears with its block; leader drops straight on the column. |
| comparison 2 Sommer | Dark wedges under the eaves in the tinted room; sun label touching the heading; thermometer title on the eave. | Tint follows walls and roof underside (`house_interior`, new shared helper with test); labels clear. |
| comparison 3 Kühlsystem | Air as loose curves through closed windows; panel numbers on other baselines than their names; shading chip over the sun rays. | Four ducts of one constant width, supply through the wall below the sill, extract above the upper window, air visible inside; panel aligned; chip above the rays. |
| internal 1 Büro | "Innenputz 1{,}4 cm"; temperature appeared over the layer names. | "1,4 cm"; layer names are gone first. |
| internal 2 Mensch | Heat rings stayed behind when the runner moved; watt scale without people; small split bar, second standing person for a seated one; formula clause 13 s of standing picture. | Rings follow the body; small figures on the scale; larger bar with the values inside; the terms pulse one after the other with their place on the scale. |
| internal 3 Geräte, Licht | First clause names a lamp that was not there and nothing moved; "P light" in German; formula colours other than the bar colours; "0 W" before the bars. | Lamp present, every source gives off heat in sync; "P Licht"; result red, installed power yellow, factor cyan as in the picture; values tied to their bars. |
| internal 4 Summe | "2 W" beside an empty bar; number line squeezed 0.05 u between house and panel; shading, mass only as chips. | Values appear with their bar only; one panel holds symbols and numbers; still 5 people per floor, 1.9 m apart, 12 % larger; blinds lower and slabs light up when named; the sum of the cooling load gets the panel for itself. |
| internal 5 Minderung | Bar segments without names, 2 020 W beside a room with one worker; devices red here and cyan everywhere else; "Architektur zuerst" without any picture. | Names beside the segments, "10 Arbeitsplätze" under the bar; devices cyan; three levers appear one by one. |
| transmission 1 | Formula panel on the ground; first clause (heat flows inwards) showed nothing; air column at 32 °C almost empty, so 61 °C looked ten times as warm. | House higher, panel 0.2 u clear; inward tracks square to roof and walls; thermometer scale from 0 °C. |
| transmission 3 | Panel on the ground; label "Taupunkt" on "Raum"; sun over the eave. | Clear. |
| solar 1 | Ground as a red line; irradiance card with tiny text; five curves without names until the end, north and south in nearly the same colour. | Soil band with layer lines; large card; key above the chart from the start, north white; design value away from the time axis. |
| solar 5 | Panel on the floor slab; tiny irradiance card; two texts blended over each other in the last clause. | Panel clear; readable card; the card leaves first. |
| sizing 2 | Panel 0.1 u under the slab. | 0.2 u clear; duct, blind and cards of the last revision checked, unchanged. |
| sizing 3 | The two denominator clauses framed the same term; load line started at "0,01 · 0"; duct tags on the panel. | The frame marks exactly ρ·c or Δθ, in both formulas; the load starts with the full sun and shrinks bar by bar with the reason named; tags clear. |
| summer 1 | Percentages above their bars; night ventilation through closed windows; chapter chip on the house wall. | One line per row; sashes open for the night step and close again; chip clear. |
| summer 2 | Solar dots kept running over the germ panel; panel on "Verdunstungskühlung". | Stream ends with the collector; panel lower and thinner. |
| summer 3 | Flow chart boxes touching, arrows without heads; token slid across the labels; legend of the room chart would meet the box below. | More space, arrow heads visible, token hops between the branches. |

## Last round, found on the final renders

| Scene | Was wrong | Now |
| --- | --- | --- |
| comparison 1 | "Q_S = 0" beside a solar block that was not there yet. | The value appears with its block. |
| internal 2 | Labels slid through the figures while these turned into dots on the scale. | Labels leave first and return at the dots. |
| transmission 3 | "Taupunkt" 0.02 u into its own value, "Raum" directly on "Taupunkt", chapter chip against the axis title. | "Raum" above its point in the heat recovery step, dew point text clear of the curve, chips 0.25 u higher. |
| summer 2 | Tip of the sun arrow on "Solarkollektor". | Sun and rays higher. |
| summer 3 | Token on the arrow head at "Zu-/Abluft". | Token beside it. |

## Tests changed

- `⚖️heating-comparison/🧪️tests`: new `test_ducts_pass_the_wall_beside_the_closed_windows`.
- `🏗️authoring/🎨️visuals/🧪️tests/🐍️cooling_kit.py`: new `test_house_interior_reaches_the_roof_underside_everywhere` for the added helper `house_interior`.

## Checker on the final renders

German, preview profile. No reports besides captions, except: comparison 2 (2) and 3 (6), where labels lie in the empty corner of the bounding box beside the gable or in the thermometer area; sizing 3 (1), the highlight frame inside its own formula panel. All of them false positives, checked on the picture.

## Watched

All 17 scenes: all sheets (one frame every 2 s) looked at. In internal 2, summer 2 and sizing 2 one small item moved after or shortly before; there the changed clause was looked at again on a new render. Not checked: English version, 1080p profile, `🗺️roadmap`.

## Opening windows

Summer 1 (night step) uses `window_opening`, because `open_window` / `pose_animation` do not move the sash.

## Open

- Internal 2 ends with 50 persons, 10 on each of 5 floors: a counting picture for "fünfzig Personen mal 120 W". The limit of 5 per floor is kept in every room scene.
- Flows pause for about 0.35 s when the caption changes.
- In summer 3 the arrows between directly neighbouring boxes are very short.
- `❄️cooling/🎬️clip/🧪️tests` (chapter) has 2 errors that exist in the committed version too: `room_section` missing in internal-gains, `horizon` not defined in the test scope.
- Posters not renewed.
