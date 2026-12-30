# 🏠️ corner-football-house — third pass

Scripts: `assets/corner-football-house/plan.py` (numbers), `model.py` (solids), `drawings.py` (drawings, layout), `kernel.py`, `author-corner-football-house.py`. Frame: x west (corner street, nose), z south (pool garden); north is the side street.

## Redesign (third pass)

| Item | Before | Now |
|---|---|---|
| South façade | two rows of 0.4 m windows above three unrelated ground openings | One glass wall 5.2 × 5.45 m, two storeys high in front of the dining void, with a transom at the ground storey head (2.55 m); beside it two door-high sliding openings of 1.6 m (kitchen, living) with 0.8 m piers, symmetric on the ground block; in the upper wall two picture windows 1.6 × 1.3 m (child 3, master) whose head and sill are those of the rows. Every edge lies on the 1.2 m axis grid of the rows |
| Bridge wall | | The glass wall lies in the back span, where the wall stands on the ground storey piers; its top chord of 2.25 m bridges 5.2 m. The picture windows lie between the chords (1.55 m below, 2.25 m above). The north wall stays whole |
| North façade | rows ended with a lonely pair behind a gap | Both rows end at the same axis (j = 18, x 22.9) on north and south; the nose end is closed on purpose. The ground row uses the same axes and its head is 2.55 m like every ground opening |
| Entrance hall | 22.8 m², one bench | 17.0 m² with bench and console; the surplus is an office of 10.1 m² at the entrance (window to the forecourt) |
| Cloakroom, WC | WC door on the hall, toilet on its axis | Hall → open cloakroom (3.0 m², wardrobe, shelf) → sliding door → WC (3.3 m²); the toilet is not seen from the hall; WC on the north wall with windows |
| Gallery | 25.5 m², scattered seats | 21.8 m²: landing with an armchair at the void, strip beside the stair, a lobby with a low bookcase, and a 1.5 m passage that ends in the glass door to the terrace and the pitch stair |
| Upper study | 19.6 m², read as a lounge | Playroom 23.1 m² with a sofa nook, glass front to the terrace; the workplace is the office below |
| Upper WC | door on the gallery, no window | Gallery → lobby with cupboard → WC on the north wall with windows |
| Rooms and void | void edge inside the kitchen | Kitchen 5.4–8.0, dining 8.0–12.4 under the void, living 12.4 to the west wall |
| Shafts | none | Three storey-high shafts in plan and model: WC stack, bath/laundry over shower/plant room, master bath to a shaft at the spine wall (hidden in the dressing wardrobe above and the living room shelf below) |
| Children's rooms | wardrobe 0.1 m from the door swing | Doors swing into the rooms, wardrobes 0.3 m clear; every desk has its chair |
| Site | flat plate, pavings as loose rectangles, block 3 m deep | Datum −2.15 m (0.5 m below the pool pit). One solid per surface: soil (with a plug under the pool), lawn, asphalt streets, stone kerb, paved forecourt with carport and path, gravel bed under the cantilever with an EPDM pad (5.2 × 3.6 m) under the swing, 0.4 m gravel strip along the north wall, terrace raised to +0.13 m (2 cm below the floor) with pool, stone coping and two loungers. Stone step of 0.13 m at the entrance |
| Colours | none | 29 materials, all with `colour` (family palette), glass, safety glass, water and net with `opacity`. Outer wall layer is render at 1:50 and 1:100 (1:100 showed insulation); frames anthracite, furniture oak, sanitary ceramic, doors white, turf green, pitch lines white, pipes turquoise RAL 5018 |
| Roof edge at the nose | roof layers ran into the upstand, insulation visible | Roof ends inside the upstand, aluminium coping under the glass railing |
| Rib feet | plate | Plate with four bolts on the coping (1:50) |
| North arrow | 2 m circle, top left | 8 mm circle, needle with one filled half, N at the tip, top right of every plan |
| Lettering | 1.8 / 1.5 mm | Room names 2.5 mm, areas 1.8 mm, places 2.2 mm, figures and levels 1.8 mm |
| Dimensions | vertical ticks, loose spacing | 45° ticks of 1.5 mm, first chain 10 mm from the building, 7 mm apart: openings, rooms, overall on north and east, openings on south |
| Floor plan sheet | frame of the cropped plot | No terrain block; surfaces within 3 m, kerb and street as lines, car dashed, places named |
| Elevations | 3 m block of ground | One heavy ground line on the real levels with strokes 0.4 m deep, nothing below; far faces in the thin pen; windows with frame and pane |
| Sections | terrain over the whole plot | Terrain cut to the sheet, 0.5 m below the pool |
| Levels | marks dropped when close | Marks closer than 3 mm are spread with a leader |
| Stairs, doors | no "up" above, no handrail | Handrail line, "up" at the dot on both storeys, arrows on every sliding leaf |
| Titles | up to 68 characters | At most 24 ("Section A-A", "South elevation (garden)") |

## Section D, checked

1. Walk: kerb → forecourt (±0.00) → step (+0.13) → door (+0.15) → hall → all rooms; dining slider → terrace (+0.13) → pool steps / lawn; stair → gallery → glass door → terrace → pitch stair → gate → pitch. Guards: loggias and terrace glass 1.10 m, parapet 1.10 m, nose glass 1.10 m, void and stair well 1.00 m, roof well pipe and glass 1.00 m. The validator's `house-model-*` rules (openings, walls, floors, ceilings, stairs, guards, supports) report nothing.
2. Openings: body, layout and plan come from the same lists. The upper lights of the glass wall are listed as ground storey windows up to the storey height (the layout cannot name a void).
5. Swing at x 23.0, z 4.2: 5.7 m to the wall, 4.5 m to the path, pad 2.6 m ahead and behind.
6. Upper bathrooms and WCs have windows; lobby and cloakroom have none and need none.
7. Audit findings: hall, gallery, slot windows, guest desk before the window, stair foot, wall above the living room (wall beam, see second pass) settled; corridor end is a window seat; loggia east is the children's private loggia with a glass guard.

## Programme

| Storey | Rooms (m²) |
|---|---|
| Ground | Kitchen 18.4, Dining 31.1, Living 32.3, Entrance hall 17.0, Corridor 14.2, Cloakroom 3.0, WC 3.3, Office 10.1, Plant room 9.7, Guest room 15.5, Shower room 8.4, Pantry 2.9 |
| Upper | Child 1, 2, 3 each 20.9, Corridor 14.6, Linen 2.5, Bathroom 13.3, Laundry 9.7, Lobby 2.4, WC 2.4, Playroom 23.1, Gallery 21.8, Master bedroom 35.1, Dressing 9.7, Master bath 10.8 |
| Outside | Loggia east 27.4, Master loggia 21.9, Terrace 53.7, Pitch 240 |

Mass 1309 t (house without terrain and water).

## Proof (final file, published 24 December 00:02)

- Full proof `r3-validate.ts --file … --volumes`: `VALID file/corner-football-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`
- Check CLI: `✓ corner-football-house (1/1)`
- Silhouette gate:
  - `corner-football-house 1:500 self-weight | elevation iou 0.985 h 0.0530 | front iou 0.993 h 0.0419 | plan iou 1.000 h 0.0187 PASS`
  - `corner-football-house 1:200 self-weight | elevation iou 0.997 h 0.0300 | front iou 0.998 h 0.0300 | plan iou 1.000 h 0.0075 PASS`
  - `corner-football-house 1:100 self-weight | elevation iou 0.997 h 0.0187 | front iou 0.998 h 0.0212 | plan iou 1.000 h 0.0037 PASS`
  - `corner-football-house 1:50 self-weight | elevation iou 1.000 h 0.0133 | front iou 1.000 h 0.0133 | plan iou 1.000 h 0.0019 PASS`
- Publish: `manifest row replaced; collection single-family-houses has 8 assets; powerW 4950`
- Styles, made once after the last publish: `styles 6, renditions 5, scales 20, manifest rows 1, problems 0`

On the way: the gate failed on a 0.1 m slit beside the terrace door (frame post not drawn), on the proud frame of the glass wall and on the bolts of the rib feet (below the body's silhouette, now left out of the 2D views); the model rule `house-model-wall` asked for the fanlight over the terrace door as a layout opening; a hole that touches the outline is refused (nose coping). All fixed in the scripts.

## Styles

All five kits (`🧰️aquarell`, `🧰️goofy`, `🧰️retro`, `🧰️futuristic`, `🧰️manga` `/corner-football-house.py`) follow the new house: datum −2.15 m, the glass wall with its sliding leaf, both picture windows, the door-high openings on the new axes, rows that end at the same axis north and south, the glazing of playroom and gallery passage. Each was looked at as a 3D sheet at 1:100 from the garden side; no net is a closed surface.

## Views opened after the last change of the model

1:50 light solid: ground and upper floor plan, roof plan, sections A, B, C, elevations north, south, east, west (contact sheets). 3D 1:50 in material colours: eight sides (turns 30, 75, 120, 165, 210, 255, 300, 345), from below, cut. Five styles at 1:100.

## What remains

- Not opened: the 1:100, 1:200 and 1:500 sheets after the last change (proved by validator, check CLI and gate only), and the plans after the two last fixes of the terrace door (elevations only).
- The upper lights of the glass wall are layout windows of the ground storey cut at the storey height; the layout cannot name a void (wish in `requests.md`).
- The styles do not show the gravel bed, the play pad, the raised terrace level and the loungers; aquarell paints the north side in 2D, so its south front changed in 3D only.
- ~~The upper WC has a lobby, but the master bath toilet is seen from the bedroom door when both doors are open.~~
- At 1:100 render and insulation are one solid of render (a 40 mm layer leaves a wedge under the 15 mm feature at the 75° corner).
- The far pen of the elevations equals the body pen at 1:200 and 1:500 (print check: feature = geometry + pen).
- Acute north-west corner: the joint 1 to 9 cm from the arris stays (solids end square).
- 24 Dec: master bath toilet moved behind the door wall (the door shows the basin); pool terrace drawn in the elevations; cloakroom, pantry and lobby labels clear of furniture. VALID, chain PUBLISHED, styles 0 problems, label audit clean.

- 🏷️ 1:100 room lettering of master bath, plant room, pantry, shower room, lobby and upper WC set clear of door arcs, fittings, walls and section lines: `LETTERED_AT`.
