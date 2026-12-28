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

The slope house and the corner house are the governing cases (chord stress about 15 of 17 N/mm²). Not checked: fire, fatigue, dynamic loads of the pitches, connections of the ties, and the effect of openings on the buckling length. An engineer has to verify the design before anything is built.
