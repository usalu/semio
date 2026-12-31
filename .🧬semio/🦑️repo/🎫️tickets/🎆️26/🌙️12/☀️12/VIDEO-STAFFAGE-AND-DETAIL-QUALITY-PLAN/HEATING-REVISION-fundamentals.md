# Heating revision: fundamentals clip (nine beats)

Clip `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/🧲️fundamentals/🐍️.py`. All nine beats were rendered as `-ql` videos before the work and reviewed as contact sheets; changed beats were rendered again. Before/after frames are in `~/Desktop/semio-screenshots/heating-revision/fundamentals/` (`<beat>_before.png`, `<beat>_after.png`).

## Defects found (before) and what was done

| Beat | Weak before | Done |
| --- | --- | --- |
| Shared stage (1-5) | Empty black room, grey radiator box (the catalog front view has no thermal fill), 35 cm wall with the generic insulated layer proportions although Beats 5/8 compute the uninsulated 1960 wall, hatched ground line, empty night, hard right edge of the sky. | Wall is the 1960 wall (40 cm, layer lines 1.5 / 36.5 / 2 cm from `WALL_1960`); soft temperature field (`_haze`: warm air under the ceiling, chilled air at the wall, cold night over the snow); frozen soil with drifted snow cover and roof snow; radiator face washed hot with a top grille over the catalog cast; true-metre passer-by outside (new catalog cast `heating-fundamentals-passer-by`, standing adult in `winter-clear-night`); backgrounds bleed past the frame. |
| 1 DreiWegeDerWaerme | Static labels, flow lanes without a thermal reading. | Temperature field grows with the live Δθ tracker (no difference, no field); indoor and outdoor thermometers (`thermometer_glyph`) follow 20 -> 19 and 0 -> 1 °C with the readout morphs. |
| 2 Waermeleitung | `Energie` lane ran through the roof slab; relay was only visible in the lens. | Lane moved above the section; a sweeping front band in the lens follows the relay; narrated surface temperatures 16,3 °C / 1,1 °C (from `_wall_profile`) appear beside the lens. |
| 3 Konvektion | 14 dots on an invisible loop, a dark brown wall strip, no sense of density or temperature. | Two nested streamlines with arrowheads and colour by air temperature, driven by one scene clock (no pops between plays); the flow opens with the narration (`reach` front); cold boundary layer down the wall; an air parcel rides the front and a card reads its live θ and ρ = p/(R·T) (31 -> 24 -> 17 °C, 1,16 -> 1,22 kg/m³); radiator halo follows the real cast. |
| 4 Strahlung | Abstract strip with two arrows. | Black-body curves (Planck, normalised) of the sun at 5800 K and of room surfaces at 20 °C drawn on the wavelength strip, Wien maxima dashed down to 0,5 and 9,9 µm; panel no longer covers the beat heading; sky tag clear of the passer-by. |
| 5 Zusammenfassung | Temperature profile drawn over the room ceiling and ground, straight from surface to surface. | Zoom card in the free half with leader lines from the wall: profile through the layers of the 1960 wall (kinks at every boundary, films as green bands), layer bar, q = U·Δθ = 28,6 W/m², the four narrated values tagged; the card fully covers the outdoor label. |
| 6 VonWegenZuZahlen | Flat coloured blocks, small and low in the canvas, colliding tags. | Shared `_wall_section` at 7 u/m with mortar courses and mineral-wool fibre, green surface films, warm and cold zones, flow lanes during the layer and plan clauses, tags staggered; insulation in the project colour (yellow). |
| 7 Waermedurchlasswiderstand | Plain orange square, flat heat band, `R_T` line collided with the live `R` formula. | Block and mineral-wool texture follow the live thickness, temperature tint across the layer (orange to teal), white profile line, material colours masonry -> insulation, sum line moved clear. |
| 8 UWert | Cards small, no profile, flat colours; R_T panel touched the caption. | Both cards at 6,2 u/m with textures; temperature profile through every layer (the brick stays warm behind the insulation: > 85 % of the drop in the wool). |
| 9 WaermestromFormel | Facade a flat tinted box with only horizontal lines. | m² grid (vertical lines every metre) with an out-of-page flow glyph per square metre sized and lit by q = U·Δθ (doubling the width adds columns, Δθ doubles the glyphs, insulating shrinks them); insulation skin appears with the U change; legend. |

## Shared code

No shared visuals helper was added or changed. Local helpers: `_haze`, `_snow_cap`, `_passer_by`, `_stream`, `_streamline`, `_reveal`, `_parcel`, `_air_theta`, `_air_density`, `_planck`, `_planck_mark`, `_profile_card`, `_wall_section`, `_wall_profile`, `_wall_profile_line`, `_facade_cells`, `_flow_glyph`. One new catalog cast: `heating-fundamentals-passer-by` (visuals `🧍️staffage/🔣️.json`).

## Tests

`🎪️tests/🐍️.py` + `🎪️tests/🔣️.cases.json`: stage wall, wall profile (numpy Kirchhoff network as the independent solution), air loop (scipy gas constant, ISA density), Planck/Wien (scipy constants and optimizer), profile card geometry, wall section, facade cells, material colours, Beat 1 haze. Visuals `🐍️scenes.py` closeup test updated: stage wall 0,40 m (was 0,35 m).

## Verification

* Clip tests `🎪️tests/🐍️.py`: 19 pass. Durations of all nine beats are unchanged to the frame against the earlier renders; narration keys, `hold_for` budgets and the 14 morph ids and durations were not touched.
* Frames: each beat rendered as `-ql` video before and after, reviewed as contact sheets; Beat 3/4/5/7/9 additionally as `-qm` stills after the last layout fixes (profile card, spectrum panel, label plate).
* Visuals tests: `course_staffage`, `labels`, `sections`, `transforms` pass; `staffage_only` mirror rule now declares the passer-by (`standing-adult`, mirrored call in fundamentals).

## Not mine, still failing

`scenes`: `test_heating_plant_equipment_has_one_metre_and_connected_flue` (calculation clip); `section_consumers`: `test_heating_plant_construction` (`_window_wall` missing in the calculation clip); `staffage_only`: mirror declarations for cooling internal-gains and demand system-losses, the stale `🧪️architecture` entry, `unit_block`/`_lattice` rules; `integration`: caption fits of cooling beats and the physics constructor bounds; missing `SEMIO_TEACHING_OUTPUT_ROOT` elsewhere.

## Open points and decisions

* No window in the shared stage (Beats 1-5 are about the opaque wall; the lens of Beat 2 would hide it anyway). Windows live in Beat 9's facade and in the other heating clips.
* Radiator: the catalog front view has no thermal fill (plain grey), so the heat is a colour wash over the real cast. A fix in the asset would remove the overlay (`_radiator`).
* The outdoor passer-by shows body heat in orange like the indoor person (thermal span 25 K around the cold air); true, but not a "cold" figure.
* Beat 9 keeps 0,25 u/m so that doubling the width to 24 m still clears the gauge; a larger facade needs a layout slot for the gauge.
* Insulation uses the conduction clip's yellow, masonry stays orange (the conduction clip draws brick red, which is the heat colour here).
