# Full pass: ventilation video (night of 2026-12-28)

Clips: `🌬️ventilation/🎬️clip/` `❓️need`, `📦️volume`, `🌡️heat-flow`, `🪟️natural`, `⚙️mechanical`, `🤝️handoff` (21 scenes) with `🧪️architecture`.

## How this was checked

- `LAYOUT_CHECK=1` samples at the end of each play only. For this pass the same function (`layout_conflicts`) was also sampled every 0.3 to 0.6 s of scene time during the render (called "probe" below), so text collisions in the middle of a movement are listed too.
- "Sheets" are contact sheets of the whole scene, one frame per 1.5 s.

## Decisions that hold for all scenes

- **Windows that the caption calls open are seen open.** The closed sash is cross-faded for the pose from `window_opening`, as in cooling 💧️transmission-humidity (`_opened` in need, `_swap_sash` in natural). `open_window` is no longer used in these clips. The window dial in natural Beat 1 keeps its existing tracker with `window_opening`.
- **Two additions to the shared visuals module** (new names, nothing existing changed): `fade_through` (text exchange on one spot: the old reading is gone before the new one appears, also for symbols travelling into a formula) and `carry_caption` (like `swap_caption`, but air and heat keep running while the subtitle changes; before, every stream vanished and restarted at each clause).
- Air enters from outside, passes the opening, and leaves again to the outside; no path runs through a person or furniture. Used air is orange, fresh air cyan or blue, hot outdoor air red.
- One colour per quantity over the whole video: sensible heat red, latent heat blue-green, Winter orange tags, Summer blue-green tags. In the handoff scenes sensible and latent summer heat had the same colour.

## Scene by scene

### ❓️need Beat 1 (what ventilation has to do)
- Was: room small in the middle, humidity shown as a line of vapour with no link to its gauge, smell invisible, and the text said 120 W while the gauge sank; the row of air boxes was still there when the formula came.
- Now: two women read, two men talk facing each other. Every breath leaves the mouth and leaves a yellow CO₂ dot in the room, droplets gather over the heads, green wisps stand for smell. The same three signs head the three gauges. When the windows open, dots leave through the exhaust window and all three gauges fall; the emission stays at 120 W because the people do not stop. Zuluft and Abluft are written at the windows. Winter and Sommer cards have the same size with snow cloud and sun.
### ❓️need Beat 2 (way through the house)
- Was: windows closed while air passed, room labels on the air path, small thermometers without names, ground missing.
- Now: windows open, thermometers named and in season colours, the Δθ bracket between their levels, snow or warm ground, Q̇_V arrow at the wall between the two windows, a Winter/Sommer pair of arrows at the end.
### 📦️volume Beat 1 (inner volume)
- Was: house small, loops of air through the people, several dimension lines at once.
- Now: house one third larger, walls and slabs are subtracted one after the other and stay as dimmed blocks, dimension lines leave before the ratio 440/580 appears. The outline of the house no longer tears over the numbers on its way to the bar.
### 📦️volume Beat 2 (air change rate)
- Was: windows closed during an air change, use rooms the size of a stamp, a chalkboard 4 m wide.
- Now: windows open, the use rooms are zoomed and shown one after the other; each value leaves its room as a dot and lands on the common n scale, board drawn at true size.
### 📦️volume Beat 3 (volume flow)
- Was: axes close to the caption, bar names vanished.
- Now: chart higher, names stay with their bars, n is seen acting on V before the product is read. The four people are framed one by one and each frame becomes one 30 m³/h share (before, the figures dissolved into shards that flew over people, wall and text).
### 🌡️heat-flow Beat 1 (heat capacity of air)
- Was: one cube for two densities; the caption had a typed `\n` in Beat 3.
- Now: larger cube, a second cube at 5 °C beside it for the denser air, c_Luft framed when it is named.
### 🌡️heat-flow Beat 2 and 3 (sensible and latent)
- Was: rows of name, bar and value ran into each other, windows closed.
- Now: rows one step apart, windows open, ground in season colours. Symbol and name above each bar share one baseline. The caption text of Beat 3 is unchanged, only the line break is a real one now.
### 🌡️heat-flow Beat 4 (one formula, two seasons)
- Now: houses and bars further apart, labels beside the piece they name, a frame exactly around the latent piece when humidifying is mentioned.
### 🪟️natural Beat 1 (window as a regulator)
- Was: dial moved while the sash stood still.
- Now: sash, percentage, gauge and room air move together; vapour collects when shut; the three things of the rule are framed in turn.
### 🪟️natural Beat 2 (burst or tilt)
- Was: one energy bar was left behind, the label lay over "gekippt", two rules cross-faded over each other, tilted window looked closed.
- Now: wide-open and tilted poses are different at a glance, air enters low and leaves high in each, energy bars 340 Wh against 830 Wh grow piece by piece. The equation moved right so it no longer sits under "neue Luft".
### 🪟️natural Beat 3 (cross ventilation)
- Was: windows closed, formula lay close to the slab, lowest air row at head height.
- Now: both windows open, pressure and suction side with arrows, streams crowd in front of the small outlet when A₂ shrinks to 0.10 m², areas count to zero when the windows are shut in winter. Air rows start 8 cm above the seated heads. Formula at full size, the room was moved up and scaled instead. The two fractions arrive in the formula only when A₁ and A₂ fly in; symbol and value share one baseline.
### 🪟️natural Beat 4 (buoyancy)
- Was: openings were dashes, density was only a number.
- Now: louvred wall vent and capped roof shaft, two boxes of 1 m³ with more dots for cold air, chain Δρ → Δp → v → V̇ filled step by step next to the formula in use (all formulas at the size of the clip), the shaft grows and the chain counts up.
### 🪟️natural Beat 5 (night ventilation)
- Was: windows closed at night, chart small, slabs without temperature, winter rays through the wall below the sill.
- Now: slabs load (27 °C) and unload (22 °C) in colour, blind in front of the window by day, windows open by night, the ≈ 4 K bracket stands at the end of the two curves and its value between their names, clear of every line. Rays pass the glass only.
### 🪟️natural Beat 6 (limits)
- Was: caption spoke of an open window, the picture had only two dashes for openings.
- Now: vent with louvres and shaft with cap, plus a window that opens when it is mentioned; pollen, dust and noise come in through it. Gauge swings with the weather. Four gaps listed one by one.
### ⚙️mechanical Beat 1 (three types)
- Was: three tiny rooms, openings as arrows.
- Now: three rooms side by side over the whole width, fan where a fan is, louvre or joints where there is none, pressure sign under each.
### ⚙️mechanical Beat 2 (heat recovery)
- Was: exchanger tiny, η as a separate gauge over the panel, winter arrows stayed on in summer.
- Now: exchanger fills the middle, its channels change colour along the way, duct mouths are open pipes, each temperature sits at its port. η reads next to the core.
### ⚙️mechanical Beat 3 (central, window, push-pull)
- Was: small rooms, ducts in pieces.
- Now: three cards with real rooms, ducts from the roof unit are one pipe of constant width, the push-pull unit shows its two half cycles in turn, 80 / 10 / 60 % frames exactly on the number.
### ⚙️mechanical Beat 4 (duct section)
- Was: section and cross-section unrelated, particles hardly seen.
- Now: longitudinal section and cross-section joined by projection lines, a narrower duct shows faster particles.
### 🤝️handoff Beat 1 (nine quantities)
- Was: card names 5 px high, result rows pressed onto the caption, numbers only.
- Now: names readable on two lines, five rows with clear distance, every heat flow also as a bar (red sensible, blue-green latent) on one scale for winter and summer, both sums framed for cooling and the sensible one for heating.
### 🤝️handoff Beat 2 (what the next videos take)
- Was: small house without ground, windows closed, air looped through the slab and the people, sensible and latent summer heat in one colour, text 20 pt.
- Now: larger house on soil, each open window lets air in low and out high, bars on one scale with names Winter and Sommer, storage slabs light up at night ventilation.

## Checks on the final state

Every scene was rendered at 1280 x 720 after its last edit and all its sheets were looked at in that state, with the exceptions named in the table. "Probe" is the number of findings of the dense checker, `LAYOUT` the number of findings at play ends without "caption has N lines" (known counting artefact).

| Scene | Probe | LAYOUT | Watched in the final state |
|---|---|---|---|
| need 1, need 2 | 0, 0 | 0, 0 | yes, yes |
| volume 1 | 5 | 1 | all sheets one edit earlier; the edited part (bars, 53 to 58 s) again after it |
| volume 2 | 29 | 1 | yes |
| volume 3 | 51 | 6 | sheet 3 and the edited part (47 to 53 s) in the final state; sheets 1 and 2 before the last edits, which do not touch them |
| heat-flow 1 | 11 | 0 | yes |
| heat-flow 2 | 0 | 0 | yes; sheet 1 seen in an identical earlier render |
| heat-flow 3 | 14 | 0 | yes |
| heat-flow 4 | 0 | 0 | yes |
| natural 1 to 6 | 0, 0, 7, 0, 0, 0 | 0 | yes; natural 5 first two sheets one edit earlier, before the edited step |
| mechanical 1 to 4 | 0, 6, 0, 0 | 0 | yes; mechanical 2 first three sheets one edit earlier, which changed only the frames at the end |
| handoff 1, 2 | 19, 0 | 0, 0 | handoff 1: sheets 2 to 7 in the final state, sheet 1 one edit earlier (exchange timing only); handoff 2 yes |

The remaining findings were looked at in frames. They are: a text against its own copy in the first frame when it leaves for a formula; labels that are fully transparent at that moment; the V label on its own volume (intended); the two hand-over chips beside the panel of volume 3, which touch nothing.

New rule used everywhere: formula panels keep at least 0.2 units to the caption below and to the text and slab above. The probe reports smaller gaps.

## Tests

- Ventilation: transitions 7/7, numbers 5/5, architecture 30/30, volume 2/2, mechanical 1/1.
- `🐍️transitions.py` (4 failures before): the document was wrong, it still described the transitions of an older scene version. Document corrected.
- `🐍️numbers.py` (1 failure before): the test was wrong, not the scene. It demanded the exact 0.069 m³/s in the subtitle, which rounds the flow to 250 m³/h. It now checks the exact value in the formula panel, against the new `flowM3S` in `🔣️.numbers.json`, and still checks the rounded one in the subtitle.
- `🔣️.cases.json`: cross-ventilation room metre 0.8 and floor −0.17, air rows above seated heads, `fadeThroughNear`.
- New tests: text exchange never shows two readings, picture keeps moving during a caption change, open windows use the projected pose, the limits scene opens a window for dust and noise.
- Shared visuals tests: `🐍️scenes.py` 15/15. Its case `moisture_offset_x` changed from 0.4 to 0.0: the droplets now rise above each person's own head; 0.4 would put them into the face of the person opposite.
- `🐍️staffage_only.py`: 41 tests, 6 failures, none in ventilation (heating internal gains 1, cooling internal gains 2, physics 3). Declared with a reason: volume `_pf_house`, natural `_roof_shaft` and `_wall_vent`.
- `🐍️course_staffage.py`: 4 of 5. The failing one lists casts no clip uses any more, see below.

## Open points

- `ventilation-volume-blackboard` and `ventilation-furnishing-table` are no longer used by any ventilation clip; `shared-radiator-thermostat-front` is unused too (not from this pass). The shared manifest was not touched, so `🐍️course_staffage.py` reports them.
- Windows change from shut to open by a cross-fade, not by a swing, because `open_window` does not move the sash and may not be edited.
- The V̇ formula in natural 4 is set to 95 % by the width limit of the shared formula panel.
- The soil band under a house comes closer than 0.2 to the formula panel in the heat-flow scenes; the house slab itself keeps the distance.
- `🧪️tests/🐍️integration.py` expects older caption texts in 14 places; the captions were not changed in this pass.
- The "Zuluft" label in mechanical 3 stands only about 0.07 units from the window; it does not touch it.
- The full video was not rendered; that is left to the final render.
