# 🥪️ Fourth Pass: EPS Shells, Chosen Windows, One Pipe (2026-12-28)

Order of the dev: windows chosen for every room (a cantilever wall is a beam: no large and no crowded openings), only the cut-out of a window visible in 3D, every curved pipe one elegant line, the special EPS construction, one kind of facade per house, every corner solved in its layers.

Reference house, finished: `../assets/slope-cantilever-house`. Kit: `../assets/shell/shell.py` with `test_shell.py`.

## Construction (every house)

| part | build-up, outside to inside or bottom to top |
|---|---|
| wall 400 mm | outer skin 60 mm pigmented concrete (30 mm relief in front of it where the facade has one, taken from the EPS), EPS 280 mm (250 mm with relief), inner skin 60 mm fair-faced concrete |
| floor | skin 60, EPS, skin 60, finish 70 mm (`shell.slab`) |
| roof | skin 60, EPS, skin 60, membrane and gravel 80 mm |
| cantilever soffit | the lower skin itself, pigmented, running from outer face to outer face, so that it closes the EPS of slab and walls |

- The skins carry everything: section of a bridge wall is `shell.stiffness(depth)`, two skins per wall. No 200 to 250 mm concrete walls and slabs remain; solid concrete only in stairs, garden walls, footings and pools.
- Materials: `skin` (the pigment of the house), `concrete` (inner skins, solid parts, 2400 kg/m3), `eps` (`#f3f3ee`, 25 kg/m3, 0.034 W/mK). No `render`, no `insulation`, no mineral wool. Texts, thermal layers, structure and provenance say the same in both languages.
- Corners: the outer skin of one facade runs through, the other butts against it; EPS and inner skins butt behind; the corner rib or a smooth margin closes the relief. Openings are lined with 30 mm concrete that ties the two skins; no EPS is visible anywhere outside. A load-bearing wall below stands under both skins of the wall above.

## One facade per house

| house | the one facade | pigment | pipe |
|---|---|---|---|
| slope-cantilever-house | upright ribs between irregular planks | sand ochre #cbb18f | signal red |
| twin-cantilever-house | smooth coloured concrete | grey petrol #7f979c | pure orange |
| stacked-box-house | smooth coloured concrete | ochre yellow #d2b36a | signal violet |
| garden-veranda-house | rhombus ornament pressed in | reed green #aab292 | traffic yellow |
| corner-football-house | roundel ornament pressed in | pale terracotta #d6b3a0 | turquoise blue |
| courtyard-pool-house | tall hexagon ornament pressed in | ivory #e0d4bc | telemagenta |
| hillside-badminton-house | lying ribs between irregular planks | basalt #77756f | emerald green |
| street-court-house | irregular thick larch timbers cast into the skin, all storeys | light grey #c9c6bd with larch | sky blue |

## Windows

- Bridge walls: chosen per room (bed, bath, stair, desk, armchair, lounger decide place, sill and format), at most 0.6 m a side in the cantilever, post between two windows at least as wide as the larger of them, chord of 0.45 m above and below, closed for 1.0 m on both sides of the support. No mechanical rows. The script asserts it.
- Other walls: every window has a reason in its room and an axis in its facade.

## Pipes

`shell.pipe_line` or one closed curve; `shell.pipe_faults` is empty at 1:50, 1:100 and 1:200. One line with one purpose, bend radius at least 3 diameters, ends on a base plate, a saddle or in itself. No waves, no stubs, no second parallel line.

## Reinforcement

One light mesh per skin everywhere (Q188A); only over the support of a cantilever the upper chord of each bridge wall needs bars: `shell.chord(permanent, imposed, depth)` with the characteristic moments at the support. The material text and the structural assumption of the house name them in both languages (slope house: 8 bars of 20 mm per wall).

## Pipe: what a clean check does not see

Passing `shell.pipe_faults` is not enough. A line has only the bends its purpose needs: the corners of what it guards and one equal arc at each end. No S, no counter bend, no third radius. A stair that meets a railed terrace has its own straight, uncoloured handrail; the coloured pipe does not wander onto it.
