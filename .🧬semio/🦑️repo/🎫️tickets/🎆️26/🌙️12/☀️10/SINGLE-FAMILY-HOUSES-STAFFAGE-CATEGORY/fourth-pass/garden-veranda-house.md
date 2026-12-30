# garden-veranda-house: EPS shell pass

## What changed

- **Construction.** Every exterior wall is outer skin 60 mm with 30 mm relief, EPS 250 mm, inner skin 60 mm. Floor (0.49 to 1.00) is skin 60, EPS 320, skin 60, finish 70. Roof (3.70 to 4.15) is skin 60, EPS 250, skin 60, gravel or pavers 80. The lower floor skin runs from outer face to outer face and is the pigmented soffit. Same layers at 1:50 and 1:100, one smooth plate per wall at 1:200 and 1:500.
- **Corners.** Walls along x run through at the outer corners, walls along z butt, layer by layer. Openings have 30 mm concrete linings (60 mm round the loggia); parapet ends, gate jambs and the terrace upstand are closed with skin.
- **Plinth.** It was set back 0.50 m, so no wall stood on it. It now stands under both skins (30 mm behind the facade plane at 1:50 and 1:100, flush at 1:200 and 1:500) and ends exactly where the cantilever starts, so the span is a true 5.00 m (it was 5.50 m free). The floating joint round the house is gone for this reason.
- **Facade.** Rhombi 360 x 580 mm pressed 30 mm in as recesses, so the outermost plane is the old wall face. Rows at one height round the whole house, field centred per facade, whole figures only: none is cut by an opening, corner, canopy, stair or veranda. Every facade opening stands on an axis of the ornament (asserted). The frame of the loggia stays smooth because no whole figure fits in it.
- **Structure.** Members are the concrete skins of floor, roof and both bridge walls. The pipe is no longer a support in the model: a bent pipe with 1.4 m eccentricity cannot take the 180 to 250 kN the old roller gave it. The cantilever carries itself.
- Furniture moved to the windows: both armchairs, the loggia bench, three desks, bed and basin of the master suite.
- Helpers in the author script, not in the kit: `lined`, `merged`, `rhombi`, `abutting`, `shell_wall`, `fillet`, `pipe_runs`, `glazed` (daylight assertion), `tip_deflection`.

## Windows

| wall | room | size m | sill m | reason |
|---|---|---|---|---|
| bridge north | living | 0.60 x 0.60 | 0.60 | beside the armchair, view out sitting |
| bridge south | living | 0.60 x 0.40 | 1.20 | reading light over the back of the armchair |
| bridge south | loggia | 0.60 x 0.60 | 0.60 | garden view at the end of the bench |
| south, bar | kitchen, dining | 5.50 x 2.40 | 0 | fixed leaf for the kitchen, sliding leaf from table to veranda; ends 1.0 m before the support |
| north | study | 1.40 x 1.60 | 0.80 | axis of the room, sees who arrives |
| north | hall | 0.50 x 2.40 | 0 | side light of the door |
| west | study, child 1, child 2 | 1.40 x 1.60 | 0.80 | each at its desk |
| west | technical, bath, master bath | 0.80 x 1.20 | 1.20 | over washer level, over the tub, beside the basin |
| east, wing | corridor | 2.00 x 2.40 (2), door 1.00 x 2.40 | 0 | gallery to the veranda, door in the middle |
| east, wing | master | 1.60 x 2.40 | 0 | axis of the bed |
| south, wing | master | 2.60 x 2.40 | 0 | garden view, armchair beside it |

Asserted in the script: side at most 0.6 m, chord 0.45 m, post at least as wide as the larger window, 1.0 m closed on both sides of the support, glazed area at least 1/10 of the floor in every room except the inner WC.

## Pipe

One line, CHS 168.3 x 10, one bend radius of 1.60 m (9.5 diameters) for all three bends: plumb from the base plate 1.20 m north of the wall, one bend up to 5.15 m, east, south and west handrail level at 5.15 m, wall plate on the raised north parapet. The upstand has round corners concentric with the bends, so the glass stands on it everywhere and ends flush under the pipe. `shell.pipe_faults` is empty at all four scales, asserted.

## Numbers

| | before | after |
|---|---|---|
| mass of the house | 710.1 t | 550.7 t |
| mass of the cantilever | 72.1 t | 45.2 t |

Section of the cantilever: two bridge walls of two 60 mm skins, 3.75 m high, A 0.90 m2, I 1.05 m4. Tip deflection under self-weight and imposed load 0.43 mm uncracked (0.28 mm bending, equal to the product's solver, plus 0.15 mm shear); with a cracked stiffness of one quarter about 1.7 mm, against 20 mm (span/250). Small windows neglected.

Reinforcement over the support (`shell.chord`): characteristic moments 1155 kNm permanent and 458 kNm imposed, required 8.3 cm2 per bridge wall, 8 bars of 12 mm (9.0 cm2) in the upper chord, half in each skin; one mesh Q188A in every skin. Named in the concrete material and the structural assumption, en and de.

Pipe against "what a clean check does not see": three bends only, the rise and the two free corners of the terrace, one radius, both terrace bends turn the same way, no S; it ends 0.31 m before the gate and never enters the roof stair, which has its own straight galvanised handrail.

## Proof

`VALID file/garden-veranda-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`

## What remains

- The straight handrail of the roof stair is fixed to the north wall, but its last metre stands above the 4.65 m parapet and is held only at the raised parapet; unchanged from before.
- The east front of the loggia carries no rhombi (see Facade).
- The bar's south wall keeps the 5.50 m opening of kitchen and dining in the back span; the deflection estimate neglects it.
- `garden-veranda-house.md` still describes the earlier state.
