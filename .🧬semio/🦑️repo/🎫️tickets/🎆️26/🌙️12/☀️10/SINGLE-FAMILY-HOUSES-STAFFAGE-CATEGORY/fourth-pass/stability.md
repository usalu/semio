# 🏋️ Stability of the Thin Skins (2026-12-28)

Source: `../assets/shell/stability.py` with `test_stability.py` (hand cases; column and wrinkling formulas agree with numerical solutions by SciPy). Preliminary design values after EN 1992-1-1 (1.35 / 1.5), no code verification.

**Finding:** two 60 mm skins with EPS alone between them would buckle: in eight of eleven cantilevers the buckling load lies below the design force, in two just at it (1.01), and nowhere near the wanted factor of 3. The skins need ties. The houses now have:

- in the walls glass-fibre pins of 12 mm, 16 per m², in crossing pairs through the EPS;
- in floors and roofs lattice girders with glass-fibre diagonals (12 to 18 mm, every 0.4 m).

Glass fibre instead of steel, because steel diagonals would raise the conductivity of the core by a third and more; with glass fibre the U-values stay as stated (change below 5 %).

Every house carries the result among its structural assumptions (English and German). All girders are modelled at 1:50 and cut in the sections: those of the corner house roof, which carries the pitch, in its own model, the others by the kit `../assets/shell/ties.py` (clipped to every core and its openings; an independent check finds none outside its core). The pins of the walls are named, not modelled: thousands of 12 mm parts per house that no view shows. The weight of the girders (about 0.1 % of a house) is not in the mass figures.

## Assumptions

Cracked concrete with 35 % of 33 GPa, long-term EPS 150 with a third of its short-term stiffness, storey height 2.8 m, support force spread over 3 m of skin pair (wall below and joining wall), least factor 3.0 against buckling. The floor holds the lowest strip of the compressed chord, with its real depth over each cantilever.

## Result

Buckling load of a wall: 0.30 MN/m with EPS alone, 4.00 MN/m with pins; wrinkling at 220 N/mm2.

| cantilever | force under support MN/m | stress N/mm2 | buckling, EPS alone | buckling, tied | chord stress N/mm2 | chord, tied | faults |
|---|---|---|---|---|---|---|---|
| slope | 0.44 | 3.6 | 0.69 | 9.1 | 15.2 | 3.3 | none |
| twin | 0.39 | 3.2 | 0.78 | 10.3 | 9.4 | 6.6 | none |
| garden | 0.39 | 3.2 | 0.78 | 10.4 | 7.5 | 10.2 | none |
| courtyard | 0.23 | 1.9 | 1.29 | 17.2 | 4.7 | 27.0 | none |
| stacked top box | 0.30 | 2.5 | 1.01 | 13.4 | 10.3 | 5.0 | none |
| stacked middle box | 0.30 | 2.5 | 1.01 | 13.4 | 7.1 | 8.5 | none |
| street | 0.47 | 3.9 | 0.64 | 8.5 | 6.0 | 10.3 | none |
| hillside top | 0.57 | 4.7 | 0.53 | 7.1 | 8.7 | 5.3 | none |
| hillside upper | 0.67 | 5.6 | 0.45 | 5.9 | 7.0 | 5.9 | none |
| hillside ground | 0.84 | 7.0 | 0.36 | 4.7 | 6.3 | 6.2 | none |
| corner | 1.20 | 10.0 | 0.25 | 3.4 | 15.3 | 3.3 | none |

| slab | span m | shear kN/m | lattice girders |
|---|---|---|---|
| slope-cantilever-house | 5.2 | 26 | 12 mm every 0.4 m |
| twin-cantilever-house | 6.2 | 37 | 14 mm every 0.4 m |
| garden-veranda-house | 5.5 | 33 | 14 mm every 0.4 m |
| courtyard-pool-house | 6.7 | 40 | 16 mm every 0.4 m |
| stacked-box-house | 8.2 | 41 | 16 mm every 0.4 m |
| street-court-house | 8.2 | 56 | 18 mm every 0.4 m |
| hillside-badminton-house | 8.2 | 56 | 18 mm every 0.4 m |
| corner-football-house | 7.2 | 47 | 16 mm every 0.4 m |

The slope house and the corner house are the governing cases (chord stress about 15 of 17 N/mm²).

## Shear, windows and vibration (2026-12-29)

Sources: `../assets/shell/shear.py` and `deck.py` with `test_shear.py` (hand cases). `shear.py` reads the windows of every bridge wall from the finished house. Every house carries the result among its structural assumptions.

**Two faults found and corrected:**

1. **Corner house:** with the mesh Q188A stated so far the bridge walls would carry 1.1 times their shear resistance in the closed wall and 2.3 times beside the windows. Their skins now have the mesh Q335A (0.83).
2. **Street house:** the court roof was 0.45 m deep over 8.2 m: its lower skin would crack (3.7 against 2.9 N/mm2) and it would vibrate at 4.6 Hz, in the beat of a game. It is 0.55 m deep now, the clear height of the top storey 2.60 instead of 2.70 m, the outside unchanged but for the loggia opening, which ends 0.10 m lower (also in the five styles).

Method of the walls: load of the cantilever as a line load; the mesh as stirrups, half of the load hung up from the floor; struts between 45 and 22 degrees; beside a window the shear goes through the wall above and below it by the square of their heights, whose bending over the width of the window gives the steel along its edges; between near windows the post carries the longitudinal shear. Figures are the used share of the resistance (1 is full):

| cantilever | wall | windows | mesh per skin | struts | mesh | chords at windows | below windows | posts | steel per window edge cm2 |
|---|---|---|---|---|---|---|---|---|---|
| slope | west-wall-inner-skin | 4 | Q188A | 0.39 | 0.43 | 0.64 | 0.22 | 0.41 | 1.0 |
| slope | east-wall-inner-skin | 4 | Q188A | 0.39 | 0.43 | 0.58 | 0.18 | 0.58 | 1.1 |
| twin | bridge-wall-east-inner-skin | 1 | Q188A | 0.31 | 0.26 | 0.31 | 0.04 | – | 0.7 |
| twin | bridge-wall-west-inner-skin | 2 | Q188A | 0.31 | 0.26 | 0.43 | 0.09 | – | 0.9 |
| twin | bridge-wall-east-inner-skin | 1 | Q188A | 0.31 | 0.26 | 0.47 | 0.10 | – | 1.0 |
| twin | bridge-wall-west-inner-skin | 1 | Q188A | 0.31 | 0.26 | 0.40 | 0.07 | – | 0.9 |
| garden | n-bar-inner-skin | 1 | Q188A | 0.27 | 0.16 | 0.33 | 0.07 | – | 0.7 |
| garden | s-bar-inner-skin | 2 | Q188A | 0.27 | 0.16 | 0.43 | 0.07 | 0.36 | 0.9 |
| courtyard | wall-east-leg-court-inner-skin-cheek | 2 | Q188A | 0.16 | 0.02 | 0.21 | 0.02 | 0.23 | 0.5 |
| courtyard | wall-east-inner-skin-cheek | 1 | Q188A | 0.16 | 0.02 | 0.18 | 0.01 | – | 0.4 |
| stacked top box | top-s-inner-skin | 2 | Q188A | 0.29 | 0.27 | 0.42 | 0.12 | – | 1.0 |
| stacked middle box | middle-s-inner-skin | 2 | Q188A | 0.24 | 0.15 | 0.31 | 0.05 | 0.31 | 0.7 |
| stacked middle box | middle-n-inner-skin | 2 | Q188A | 0.24 | 0.15 | 0.34 | 0.05 | 0.31 | 0.7 |
| street | wall-east-inner-skin | 1 | Q188A | 0.25 | 0.04 | 0.26 | 0.02 | – | 0.5 |
| street | wall-west-inner-skin | 1 | Q188A | 0.25 | 0.04 | 0.26 | 0.02 | – | 0.5 |
| hillside top | top-wall-east | 2 | Q188A | 0.39 | 0.32 | 0.74 | 0.12 | – | 1.3 |
| hillside top | top-wall-west | 2 | Q188A | 0.39 | 0.32 | 0.82 | 0.14 | – | 1.5 |
| hillside upper | upper-wall-east | 0 | Q188A | 0.31 | 0.18 | – | – | – | 0.0 |
| hillside upper | upper-wall-west | 1 | Q188A | 0.31 | 0.18 | 0.60 | 0.07 | – | 1.1 |
| hillside ground | ground-wall-east | 1 | Q188A | 0.26 | 0.13 | 0.49 | 0.06 | – | 1.0 |
| hillside ground | ground-wall-west | 0 | Q188A | 0.26 | 0.13 | – | – | – | 0.0 |
| corner | north-lining | 1 | Q335A | 0.72 | 0.41 | 0.74 | 0.17 | – | 2.1 |
| corner | south-lining | 2 | Q335A | 0.72 | 0.41 | 0.83 | 0.21 | – | 2.3 |

The rows of the twin house towards the street are calculated with the line load of the 7 m side and lie on the safe side.

Method of the decks: sandwich with the stretch of the glass-fibre diagonals, under permanent load; tension in the lower skin under the frequent load; wanted frequency for sports 7.5 Hz (CEB Bulletin 209). The grip is the pressure of the girder bends, which run round the mesh bars, over the resistance of the confined concrete.

| deck | span m | tension in the lower skin N/mm2 | state | natural frequency Hz | wanted Hz | grip of the girders | faults |
|---|---|---|---|---|---|---|---|
| corner, football roof | 7.2 | 2.2 | whole | 9.1 | 7.5 | 0.45 | none |
| corner, floors | 7.2 | 1.8 | whole | 8.8 | 5.0 | 0.45 | none |
| street, basketball roof | 8.2 | 2.8 | whole | 8.3 | 7.5 | 0.72 | none |
| hillside, badminton roof | 8.2 | 2.8 | whole | 8.3 | 7.5 | 0.72 | none |
| hillside, floors | 8.2 | 2.8 | whole | 7.1 | 5.0 | 0.72 | none |
| street, floors | 8.2 | 2.8 | whole | 7.1 | 5.0 | 0.72 | none |
| stacked, floors | 8.2 | 2.8 | whole | 6.7 | 5.0 | 0.60 | none |
| twin, floors | 6.2 | 1.6 | whole | 9.1 | 5.0 | 0.62 | none |
| courtyard, floors | 6.7 | 1.2 | whole | 10.3 | 5.0 | 0.58 | none |
| garden, floors | 5.5 | 1.3 | whole | 10.6 | 5.0 | 0.55 | none |
| slope, floors | 5.2 | 1.1 | whole | 10.1 | 5.0 | 0.50 | none |

The five decks over 8.2 m reach 2.8 of 2.9 N/mm2: they have no reserve against cracking and need the attention of the engineer.

## Not checked

Fire resistance (60 mm skins on EPS are below the table values of EN 1992-1-2; what is required depends on building class and authority), fatigue, buckling of single skin strips beside openings, creep and cracking in stages of construction, earthquake. An engineer has to verify the design before anything is built.
