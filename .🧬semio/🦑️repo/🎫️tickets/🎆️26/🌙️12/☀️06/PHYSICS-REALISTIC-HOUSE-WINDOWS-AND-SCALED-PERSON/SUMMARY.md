# Realistic Windows, Blinds, Rooms and People Across the Tutorial Videos

Scenes touched: Physikalische Grundlagen beats 2 (kilowatt-hour), 5 (radiation / Raffstore), 7 (sensible and latent heat) and the Lüftung "need" beat (Was Lüftung leisten muss).

## Changes

### Windows (shared `window_glyph`, so every section window in every video)
- The sill, inner sill board and handle that stuck out of the window were removed.
- Every window now carries real section detail in the glyph itself: three-chamber frame rails with steel reinforcement (`rails`) and warm-edge spacers with gaskets between the two panes (`sash_seal`, third part of `sash`). `window_opening` rebuilds the seal on the opened sash, so open and tilted windows keep it.
- Ventilation `natural`: dropped the hand-made jamb lines and heavy joinery strokes that hid the detail; the rails are part of the composed beat.
- Kilowatt-hour scene: ring "A" on the house window plus a magnified "Detail A" inset.

### Raffstore (shared `raffstore_glyph`)
- Real dimensions: 80 mm bowed lamellae at 70 mm pitch, 120 × 140 mm head box with roller, ladder cord, 60 × 35 mm end rail. API is now `raffstore_glyph(x, y_top, y_bot, *, metre=None)` (no `depth`); all callers updated.
- Radiation beat: head box above the window head, 90 mm off the wall face, rays on every second lamella.

### Catalog ("geometry dictionary") parts
- Sensible/latent beat: winter window is the catalog `tilt-window` section (cast `physics-fundamentals-window-section`, thermal view at -5 °C) with part labels; summer coil is the catalog `finned-heat-exchanger` cold pose (`physics-fundamentals-cooling-coil`) sized for a 0.6 m duct.
- Lüftung need room: seated worker at a desk with laptop (`seated-office-worker`, typing), a reader on a café chair (`seated-reader`), two people talking (`standing-adult` pointing and idle, facing each other).

### Layer lines on every section (latest)
- Hatching removed: sections show only thin layer-boundary lines (`construction_layers`, `wall_polygon_layers`, `roof_layers`). They are built into `room_section` and `house_section` (kept out of the opaque material), so rooms and houses in the physics and Lüftung videos get them automatically; the Lüftung example house and the Stoßlüften rooms draw them too. Boundaries closer than 0.012 units to a face are left out so thin parts stay quiet.
- Winter window section (sensible/latent beat): the two floating lines are gone; the wall is a cut wall with layer lines and break marks.
- Cross-ventilation (Querlüftung), limits of free ventilation and the mechanical rooms use real thicknesses. Screenshots 17–19.

### Cooling video sections (latest)
- Houses (`house_section`) and rooms already carry layer lines and detailed windows; the office rooms (internal gains) and the solar room use real wall thicknesses and fade their layer lines in with the shell (the facade-to-shell morph is unchanged), the system-sizing rooms use the real-thickness builder. The Raffstore label of the solar room sits under the floor slab. Screenshots 29–31 (cooling).

### Heating wall layers and objects (earlier)
- The layer-explainer scenes (Von drei Wegen zu einem Kennwert, Wärmedurchlasswiderstand R, U-Wert) draw each layer as its real material through the shared `layer_texture` helper: brick courses with mortar joints (7.5 cm), sand-lime block courses (12.5 cm), mineral-wool fibre zigzag, plain plaster coats; the plan scene uses real layer proportions, and the R-value layer follows the thickness and material animation. The conduction bricks (two bricks in the same masonry) are unchanged: the hollow-brick perforations were added and then removed on request. Other heating objects (radiators, people, boiler, tank, thermostat, toaster, tealight, laptop, lamp) already come from the catalog. Screenshots 27–28.

### Heating video sections (earlier)
- Houses (`house_section`) and rooms (`room_section`) already carry layer lines and detailed windows; the internal-gains rooms use `real_room_section` (real walls, established 0.26 slabs) and fade the construction in, the shading room (solar gains) has real 0.36 / 0.30 thicknesses with layer lines, the plant house and the envelope house (door wall rebuilt) draw layer lines. Screenshots 25–26. Not changed: the heating-physics wall-gradient stage (a single-material brick wall for the λ lesson) and the small icon rooms.

### Physics fundamentals sections (latest)
- Every house and room in the physics video goes through the shared section builders, so walls, floors and roofs show layer lines and windows show the detailed sash. The rooms of the energy-conservation and radiation beats now default to real wall, floor and ceiling thicknesses (`_room` wrapper), the thermal-mass rooms keep their deliberately heavy slabs, and the Detail A inset walls carry layer lines. The winter window section is a layered cut wall. Screenshots 23–24.

### Night ventilation (Nachtlüftung) scene
- The hand-drawn shading lines are replaced by the real-size `raffstore_glyph` (head box, bowed lamellae, end rail) in front of the left window; the icon room is enlarged (3.5 × 2.0) and built at real thicknesses with wall-matched windows. Screenshot 22.

### Stack effect (Auftrieb) scene
- Rebuilt as a real situation at 0.5 u/m: one storey (2.5 m clear, layered 0.36 m walls, 0.30 m floor, 0.42 m roof), a louvred wall vent with hood and insect screen as the inlet 0.4–0.9 m above the floor, and an exhaust shaft through the roof with a ceiling grille and a rain cap. The outlet is the gap under the cap; h is measured from the vent centre, so it is 2.5 m with the short shaft and 4.4 m when the shaft is raised by 1.9 m. Screenshots 20–21.

### Windows and construction layers
- Window sash now carries its own chambered rails, a gas-filled cavity between the panes, spacers and gaskets; the fixed frame sits above and below it. All of it follows the sash when it opens or tilts.
- `construction_layers` draws built-up sections: walls (plaster, masonry, insulation, render), floor (finish, screed, impact insulation, concrete) and roof (plaster, concrete, insulation, membrane) at 0.36 / 0.30 / 0.42 m. Used by the need, volume and window-rules rooms through `room_shell` and by the Stoßlüften/Kipplüftung rooms.
- Window-rules beat: real-thickness room, a seated worker instead of a standing person. Stoßlüften/Kipplüftung beat: rooms rebuilt with real slabs, labels re-spaced. Screenshots 13–16.

### Lüftung volume beat (Volumenstrom)
- Same real-thickness room, four occupants with activities and mouth-only breath as the need beat. `room_shell`, `room_occupants` and `breath_paths` now live in the shared visuals; the need and volume clips both use them and their local copies are gone. Screenshot: `screenshot-12-volume-people-activities.png`.

### Lüftung need room
- Real thicknesses at 0.72 u/m: walls 0.36 m, floor 0.30 m, ceiling 0.25 m, 6.2 × 2.5 m clear, window sill 0.9 m, window 1.4 m. `room_section` takes a separate `ceiling` thickness.
- Breath only from the mouths; the head plumes (pathlines casts) and the green smell dots are gone, and so are the heat ripples above the heads.
- Count chips are spread evenly, which cleared the layout-guard overlaps.

### Earlier in the ticket
- Kilowatt-hour scene: person at true house scale beside the house, large thought bubble, house scale 1.1 clear of the formula panel.

### Energiebilanz video (`📊️demand`)
- `⚖️regulations`: the north-window wall cut rebuilds the right-wall layer lines.
- `♨️system-losses`: the plant room uses `real_room_section`, the cellar walls carry layer lines, and the dashed heated-envelope outline (`_envelope_outline`) now follows the real slab thicknesses so the note text is no longer crossed.
- `🧪️practice`: every room row draws roof, floor and partition layer lines that fade in with the shell.
- Rendered and layout-guarded: regulations Beat3, system-losses Beat2, practice Beat2, primary-energy Beat1 and certificate Beat1. Frames: `screenshot-32` and `screenshot-33`.

### Tests updated for the thicker real sections
- Plant anchors, radiator contacts, pipe ends and chimney top moved +0.03 for the 0.30 m slab (`🔣️scenes.json`); the physics `_room` alias now points at `real_room_section`.
- The need-room occupant and moisture tests were rewritten for `room_occupants`; the section-material helper skips construction lines; the AST-setup tests resolve dependencies transitively.
- The unused `shared-blind-lowered-mirrored` cast is removed from the manifest; allowlist entries were added for `_window_callout` and `Beat4_Auftrieb.construct`.

### Still failing, not caused by this ticket
- `test_overview_emitters_scale_with_house` (the radiator is capped by the sill), the `🔁️recap` run-time guard, the `🏭️primary-energy` upstream-scale source check, the `♨️system-losses` call-site mirror declaration, the `heat-flow::unit_block` primitive rule, and the cooling caption cases for the Kühllast narration (HEAD wording differs from the case files).
- `MediaFreshness` needs `jsonschema`, which is not installed in the teaching env.

## Tests
- Visuals: `WindowSectionDetailTest` (SciPy ConvexHull area oracle, both wall sides, seal follows the opened sash), `RaffstoreRealDimensionsTest`.
- Fundamentals: `KilowattHourSceneTest`.
- Ventilation architecture: need-room real thicknesses, occupants and breath at the mouth; old `rooms` cases no longer include the need chapter.
- 65 tests across visuals, fundamentals, ventilation, solar-gains, summer-strategy and solar-radiation pass. Earlier `🐍️scenes` failures (heating and ventilation scene tests: radiators, boiler, occupant clearance, `in_x` NameError in the test) are unrelated and still open.

## Not done
- Review frames were rendered at 720p; Beat7 was reviewed on its winter and summer end frames only, Beat5 on the outside/inside blind frames, the need beat on four frames.
- Other Lüftung chapters still draw their own rooms with thin uniform walls (`natural`, `mechanical`, `volume`); only the need room was rebuilt to real thicknesses.
- The sofa catalog poses are empty (the people are separate assets), so the sofa was not used.
- `repo` MCP was unreachable, so the ticket was created and closed manually.

Screenshots: `screenshot-1` … `screenshot-33` in this folder.
