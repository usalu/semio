# ⚖️ Volume and mass of the 280 presets (agent `masses`, 27 December)

Engine: TypeScript `🧰️framework/🔨️modules/🌳️typology` on S26. All 280 presets evaluate without error issues.

## Findings

| # | Severity | Finding | State |
|---|---|---|---|
| 1 | High | Voided slab elements (`bd-230-element`, `bd-340-element`, `bd-230-opening`): the void formers were solid prisms, so 52 to 61 % of the shown volume was air (and per-m3 GWP used it); mass neglected the plastic | Fixed: hollow HDPE shell, 2 mm wall (assumption), 980 kg/m3 |
| 2 | Medium | `earth-wickel`, `earth-wickel-plaster`: stakes and clay rolls overlapped, +80 to +85 kg (5.2 and 4.1 %) | Fixed: the roll has a hole for the stake |
| 3 | Low | Marks of openings, holes, joints and plugs carried 2500 or 500 kg/m3 (concrete walls `void`, `joint`, `plug`; wood columns `shade`), up to 2.4 kg | Fixed: token density 1 kg/m3, as the other marks |
| 4 | Info | Marks still carry a material: the engine needs one for the colour, and a material without density makes the whole mass unknown. All marks together are under 0.001 m3 per preset | Not changed |
| 5 | Info | Door "2 kg difference" (62.67 against 64.716): `single-885` fine gives 64.72 kg in TypeScript. 62.67 was the coarse level without hardware | No fault |
| 6 | Medium | Window and door profiles of PVC, aluminium and steel are solid envelopes with effective densities: mass is calibrated, **volume includes the profile chambers** | Not changed: needs real hollow sections |
| 7 | Low | Trapezoidal sheets about 9 to 12 % lighter than developed coil width x thickness: stiffening beads and side laps are not drawn; crest and trough widths are unsourced | Not changed |

Overlap check (random points inside each solid, all 280): after the fix only `tcc-beam-screws` exceeds 2 % (2.8 %, mesh bars inside concrete; 2500 kg/m3 already includes reinforcement).

## Solids that stand for voids, openings or marks

| Typology | Solids | Material, density before -> after |
|---|---|---|
| concrete slabs | `void-former` (+ new `void-former-cap`) | void-former 1 -> 980, now a shell |
| concrete slabs | `cut-void-end`, `cut-void-side` | void 1 (unchanged) |
| concrete walls | `weep-hole`, `anchor-recess`, `sleeve-port`, `loop-box` | void 2500 -> 1 |
| concrete walls | `joint-*`, `tie-hole` | joint, plug 2500 -> 1 |
| wood columns | `peg-hole`, `check` | shade 500 -> 1 |
| wood beams | `checks` | check 1 (unchanged) |

Doors and windows have no solid for an opening or a gas cavity.

## Changed presets

| Typology | Preset | Mass before kg | after | Volume before m3 | after |
|---|---|---|---|---|---|
| hybrid-slabs | earth-wickel | 1531.2 | 1450.5 | 1.8980 | 1.8307 |
| hybrid-slabs | earth-wickel-plaster | 2165.4 | 2080.8 | 1.8497 | 1.7968 |
| concrete-slabs | bd-230-element | 932.5 | 963.3 | 0.7595 | 0.3958 |
| concrete-slabs | bd-340-element | 1300.5 | 1341.6 | 1.3029 | 0.5549 |
| concrete-slabs | bd-230-opening | 567.6 | 587.5 | 0.4825 | 0.2475 |
| concrete-walls | is-wall-panel | 8400.7 | 8400.0 | 3.3603 | 3.3603 |
| concrete-walls | is-wall-board | 7502.4 | 7500.0 | 3.0010 | 3.0010 |
| concrete-walls | is-basement | 6444.0 | 6443.5 | 2.5759 | 2.5759 |
| concrete-walls | pc-wall | 3711.6 | 3711.2 | 1.4846 | 1.4846 |
| concrete-walls | t-element-200 | 2594.0 | 2593.6 | 1.0375 | 1.0375 |
| concrete-walls | cantilever-350 | 26402.2 | 26400.0 | 10.5609 | 10.5609 |
| concrete-walls | gravity-200 | 15001.8 | 15000.0 | 6.0007 | 6.0007 |

## Cross-checks

### Steel: main section kg/m (plates, bolts holes apart)

Table figures are from the author's knowledge of EN 10365, EN 10056, EN 10055, EN 10210/10219, not from a purchased table. Cellular beams are compared with the parent section (depth grows without added material, holes remove some). Sheets: coil width x thickness x 7850. Girders are built from plates and match 7850 x plate area (135.5 and 153.4 kg/m with welds).

| Preset | product | table | deviation |
|---|---|---|---|
| ipe-200 | 22.36 | 22.4 | -0.2 % |
| ipe-300-connected | 41.61 | 42.2 | -1.4 % |
| hea-200-column | 42.26 | 42.3 | -0.1 % |
| heb-300-stiffened | 116.99 | 117 | -0.0 % |
| hem-200 | 103.06 | 103 | +0.1 % |
| ipn-200-reused | 26.25 | 26.2 | +0.2 % |
| upn-200 | 25.27 | 25.3 | -0.1 % |
| upe-220-holes | 25.91 | 26.6 | -2.6 % |
| upn-350 | 60.17 | 60.6 | -0.7 % |
| angle-100x10 | 15.04 | 15.0 | +0.2 % |
| angle-150x100x10 | 18.96 | 19.0 | -0.2 % |
| tee-60 | 6.23 | 6.23 | -0.1 % |
| tee-140 | 31.24 | 31.3 | -0.2 % |
| shs-100-column | 14.70 | 14.7 | +0.0 % |
| rhs-200x100x8 | 33.95 | 33.9 | +0.1 % |
| chs-219-column | 41.65 | 41.6 | +0.1 % |
| chs-168x6 | 25.17 | 25.2 | -0.1 % |
| flat-100x10 | 7.85 | 7.85 | +0.0 % |
| flat-150x20 | 23.55 | 23.55 | +0.0 % |
| round-20 | 2.47 | 2.47 | -0.2 % |
| cellular-ipe-400 | 62.85 | 66.3 | -5.2 % |
| cellular-hea-300 | 86.59 | 88.3 | -1.9 % |
| castellated-ipe-360 | 58.38 | 57.1 | +2.2 % |
| cee-200 | 5.89 | 5.9 | -0.2 % |
| zed-200 | 5.89 | 5.9 | -0.2 % |
| zed-300 | 12.25 | 12.3 | -0.4 % |
| sheet-35 | 6.70 | 7.36 | -9.0 % |
| sheet-50 | 7.85 | 8.64 | -9.2 % |
| sheet-153 | 11.18 | 11.78 | -5.1 % |

Over 5 %: `cellular-ipe-400` (-5.2 %, openings) and the sheets (finding 7).

### Hollow core and voided slabs, kg/m2 of L x W

Hollow core: grouted self-weights of Quinn Prestressed, read as a web search summary only (other makers: 279 kg/m2 at 200). Voided: BubbleDeck Span Guide rev. 6.3 completed slab (4.34 / 5.17 / 7.94 kN/m2), which includes about 51 kg/m2 reinforcement that is not modelled. The ArchiPro double-tee page named in `📖️sources.md` answered HTTP 403: double tees are not cross-checked against a maker.

| Preset | before | after | published | deviation after |
|---|---|---|---|---|
| hc-150 | 236 | 236 | 234 | +0.7 % |
| hc-200 | 268 | 268 | 307 | -12.5 % |
| hc-250-opening | 330 | 330 | 347 | -4.8 % |
| hc-200-reuse | 279 | 279 | 307 | -9.0 % |
| hc-320 | 438 | 438 | 452 | -3.0 % |
| hc-400 | 494 | 494 | 513 | -3.6 % |
| bd-280-cast | 482 | 482 | 527 | -8.5 % |
| bd-450-cast | 839 | 839 | 809 | +3.7 % |
| voided-reuse | 422 | 422 | 442 | -4.6 % |

Over 5 %: `hc-200` and `hc-200-reuse` (-13 and -9 % against Quinn grouted; -4 and 0 % against 279; core layout is an assumption, grout not modelled), `hc-250-opening` (opening), `bd-280-cast` (reinforcement: 492 expected without it). No figure for 500 mm hollow core. Precast voided elements (135 to 165 kg/m2) agree with 60 or 70 mm concrete minus the embedded ball caps (131 and 154).

Doors: the weight check in the doors `📖️sources.md` stands (fire door leaf -16 %, steel set +9 to +14 %; product spread and hardware). Wood walls and hybrid slabs: overlap check only, no independent published figure.

### Wood columns: timber mass against density x nominal prism

Over 5 %: oak with wane and old mortise (net removal); spaced column (width includes the 60 mm gap); cross and box sections (net section is 0.032 m2, not the 0.0576 m2 envelope: 0.032 x 3 x 460 = 44.2 kg, exact).

```
  preset                          product  independent   dev
 kvh-100                           11.5      11.5   -0.2% sawn/kvh w0.1 d0.1 h2.5 D0.2 pieces2 w
 kvh-140                           26.8      27.0   -0.8% sawn/kvh w0.14 d0.14 h3 D0.2 pieces2 w
 duo-160-120                       24.7      24.7   -0.1% sawn/duo w0.16 d0.12 h2.8 D0.2 pieces2
 trio-240-120                      37.1      37.1   -0.1% sawn/trio w0.24 d0.12 h2.8 D0.2 pieces
 solid-oak-reclaimed               55.2      59.8   -7.7% sawn/solid w0.18 d0.18 h2.6 D0.2 piece
 solid-spruce-160                  27.8      28.3   -1.6% sawn/solid w0.16 d0.16 h2.4 D0.2 piece
 larch-peeled-200                  55.0      56.5   -2.7% round/log-peeled w0.12 d0.12 h3 D0.2 p
 spruce-barked-250                 61.8      63.2   -2.3% round/log-barked w0.12 d0.12 h2.8 D0.2
 pine-milled-160                   24.8      25.1   -1.1% round/round-milled w0.12 d0.12 h2.4 D0
 oak-pole-reclaimed                60.4      62.1   -2.8% round/log-peeled w0.12 d0.12 h2.3 D0.2
 glulam-200-200                    58.5      58.9   -0.6% engineered/glulam w0.2 d0.2 h3.2 D0.2
 glulam-160-320                    94.2      94.2   +0.0% engineered/glulam w0.16 d0.32 h4 D0.2
 glulam-larch-240                 116.1     121.0   -4.0% engineered/glulam w0.24 d0.24 h3.5 D0.
 lvl-133-200                       40.7      40.7   +0.0% engineered/lvl w0.133 d0.2 h3 D0.2 pie
 lvl-hardwood-200                  95.5      96.0   -0.5% engineered/lvl-hardwood w0.2 d0.2 h3 D
 spaced-2x60                       30.9      39.7  -22.2% compound/spaced w0.18 d0.16 h3 D0.2 pi
 built-up-3x60                     43.8      44.7   -2.0% compound/built-up w0.18 d0.18 h3 D0.2
 cross-240                         44.2      79.5  -44.4% compound/cross w0.24 d0.24 h3 D0.2 pie
 box-240                           44.2      79.5  -44.4% compound/box w0.24 d0.24 h3 D0.2 piece
 tapered-240-160                   44.2      44.2   +0.0% tapered/tapered-square w0.24 d0.16 h3
 tapered-oak                       51.3      53.7   -4.4% tapered/tapered-square w0.2 d0.18 h2.4
 tapered-round-larch               46.6      46.6   +0.0% tapered/tapered-round w0.12 d0.12 h3 D
 trio-douglas-240                  51.4      51.4   -0.1% sawn/trio w0.24 d0.14 h3 D0.2 pieces2
 duo-fir-200                       39.0      39.7   -1.9% sawn/duo w0.2 d0.16 h2.7 D0.2 pieces2
 solid-beech-reclaimed             34.2      35.1   -2.7% sawn/solid w0.15 d0.15 h2.2 D0.2 piece
 solid-ash-140                     34.0      34.3   -1.0% sawn/solid w0.14 d0.14 h2.5 D0.2 piece
 chestnut-pole                     36.8      37.5   -2.0% round/log-peeled w0.12 d0.12 h2.5 D0.1
 poplar-reclaimed                  26.3      27.0   -2.8% sawn/solid w0.16 d0.16 h2.4 D0.2 piece
```

### Wood beams: timber mass against density x b x h x L

Over 5 % only for shaped or built-up beams, where b x h x L is not the net section: tapered and pitched glulam (depth varies), I-joists, box, corrugated, H20, lattice and trusses (flanges, webs, members; h is not the truss depth). These are not independently confirmed beyond the overlap check.

```
  preset                          product  independent   dev
 sawn-80x180                       24.2      24.2   +0.0% solid/sawn L4 w0.08 h0.18 end0.6 apex0
 oak-reclaimed                    102.0     102.0   +0.0% solid/sawn L4.2 w0.16 h0.22 end0.6 ape
 kvh-60x200                        25.2      25.2   -0.0% solid/kvh L5 w0.06 h0.2 end0.6 apex0.9
 kvh-120x240-hanger                54.4      54.4   +0.0% solid/kvh L4.5 w0.12 h0.24 end0.6 apex
 kvh-80x160-dovetail                6.9       6.7   +2.0% solid/kvh L1.25 w0.08 h0.16 end0.6 ape
 duo-120x240                       60.5      60.5   +0.0% solid/duo L5 w0.12 h0.24 end0.6 apex0.
 trio-180x240-notched              71.3      72.6   -1.8% solid/trio L4 w0.18 h0.24 end0.6 apex0
 gl24h-100x400                    117.6     117.6   -0.0% glulam/gl-straight L7 w0.1 h0.4 end0.6
 gl28c-160x600-plate              321.4     322.6   -0.4% glulam/gl-straight L8 w0.16 h0.6 end0.
 gl24h-openings                   222.9     229.3   -2.8% glulam/gl-straight L7.5 w0.14 h0.52 en
 gl-tapered                       470.4     336.0  +40.0% glulam/gl-tapered L10 w0.16 h0.5 end0.
 gl-double-tapered                952.6     635.0  +50.0% glulam/gl-double-tapered L14 w0.18 h0.
 gl-curved                        437.6     419.3   +4.4% glulam/gl-curved L12 w0.16 h0.52 end0.
 gl-pitched                      1225.5     635.0  +93.0% glulam/gl-pitched L14 w0.18 h0.6 end0.
 lvl-45x300                        41.3      41.3   +0.0% lvl/lvl-s L6 w0.045 h0.3 end0.6 apex0.
 lvl-75x400-openings               90.6      91.8   -1.3% lvl/lvl-s L6 w0.075 h0.4 end0.6 apex0.
 lvl-x-57x360                      51.2      52.3   -2.1% lvl/lvl-x L5 w0.057 h0.36 end0.6 apex0
 i-joist-60x240                    18.2      36.7  -50.4% webbed/i-joist L5 w0.06 h0.24 end0.6 a
 i-joist-90x400-openings           38.8     110.2  -64.8% webbed/i-joist L6 w0.09 h0.4 end0.6 ap
 i-joist-45x200-hanger              9.6      16.1  -40.0% webbed/i-joist L3.5 w0.045 h0.2 end0.6
 box-beam                          82.6      90.7   -9.0% webbed/box L6 w0.09 h0.4 end0.6 apex0.
 corrugated-500                    50.9     168.0  -69.7% webbed/corrugated L8 w0.1 h0.5 end0.6
 h20-2900                          12.7      19.5  -34.9% webbed/h20 L2.9 w0.08 h0.2 end0.6 apex
 lattice-240                       21.3      31.4  -32.3% truss/lattice L3.9 w0.08 h0.24 end0.6
 truss-parallel-6m                 43.6      75.6  -42.3% truss/truss-parallel L6 w0.06 h0.5 end
 truss-warren-5m                   50.7     100.8  -49.7% truss/truss-parallel L5 w0.08 h0.6 end
 truss-mono-6m                     46.5      30.2  +53.8% truss/truss-mono L6 w0.06 h0.2 end0.6
 truss-duo-10m                     95.1      50.4  +88.8% truss/truss-duo L10 w0.06 h0.2 end0.6
```

### Wood slabs: timber mass against density x L x W x thickness

The thickness value is unused by many presets (depth follows the layers, joists or ribs), so the gross figure is wrong there, not the product (clt-100, -240, -320, composite). glulam-240, lvl-75, clt-140/120, dlt-160: openings and acoustic grooves (glulam-240: 420 x (1.2 x 7 x 0.24 - 0.5 x 0.9 x 0.24) = 801 kg, less half laps = 773). nlt-180 includes the sheathing.

```
  preset                          product  independent   dev
 clt-100-3s                       420.0     672.0  -37.5% massive/clt L4 w2.5 t0.16 deck0.027/0.
 clt-160-5s                      1009.6    1008.0   +0.2% massive/clt L6 w2.5 t0.16 deck0.027/0.
 clt-240-7ss                     2167.2    1585.9  +36.7% massive/clt L8 w2.95 t0.16 deck0.027/0
 clt-320-9s                      3362.4    1680.0 +100.1% massive/clt L10 w2.5 t0.16 deck0.027/0
 clt-160-floor                    694.2     672.0   +3.3% massive/clt L5 w2 t0.16 deck0.027/0.02
 clt-140-tile                     352.8     403.2  -12.5% massive/clt L4 w1.5 t0.16 deck0.027/0.
 clt-120-linoleum                 302.4     403.2  -25.0% massive/clt L4 w1.5 t0.16 deck0.027/0.
 glulam-120                       132.7     136.1   -2.5% massive/glulam L4.5 w0.6 t0.12 deck0.0
 glulam-160                       404.8     403.2   +0.4% massive/glulam L6 w1 t0.16 deck0.027/0
 glulam-240                       773.1     846.7   -8.7% massive/glulam L7 w1.2 t0.24 deck0.027
 nlt-120                          126.0     126.0   +0.0% massive/nail-laminated L4 w0.625 t0.12
 nlt-180-sheathed                 636.6     567.0  +12.3% massive/nail-laminated L6 w1.25 t0.18
 nlt-140-grooved                  169.6     183.8   -7.7% massive/nail-laminated L5 w0.625 t0.14
 dlt-120                          123.6     126.0   -1.9% massive/dowel-laminated L4 w0.625 t0.1
 dlt-160-acoustic                 222.2     252.0  -11.8% massive/dowel-laminated L6 w0.625 t0.1
 dlt-220-opening                  746.6     776.2   -3.8% massive/dowel-laminated L7 w1.2 t0.22
 lvl-39                            52.8      53.7   -1.7% massive/lvl L1.5 w1.8 t0.039 deck0.027
 lvl-57-c                         156.1     159.9   -2.3% massive/lvl L2.2 w2.5 t0.057 deck0.027
 lvl-75                           128.5     137.7   -6.7% massive/lvl L3 w1.2 t0.075 deck0.027/0
 box-254                          272.3     504.0  -46.0% composite/box L6 w1.25 t0.16 deck0.027
 box-294-insulated                408.5     588.0  -30.5% composite/box L7 w1.25 t0.16 deck0.027
 box-364-osb                     1252.6    1680.0  -25.4% composite/box L10 w2.5 t0.16 deck0.022
 box-242-plywood                  388.4     840.0  -53.8% composite/box L5 w2.5 t0.16 deck0.021/
 hollow-182                       208.1     336.0  -38.1% composite/hollow-box L5 w1 t0.16 deck0
 hollow-240-grit                  342.3     470.4  -27.2% composite/hollow-box L7 w1 t0.16 deck0
 hollow-320-wide                  408.5     604.8  -32.5% composite/hollow-box L9 w1 t0.16 deck0
 ribbed-227                       324.6     967.7  -66.5% composite/ribbed L6 w2.4 t0.16 deck0.0
 ribbed-flange-387                776.5    1612.8  -51.9% composite/ribbed L10 w2.4 t0.16 deck0.
 ribbed-277-opening               659.4    1129.0  -41.6% composite/ribbed L7 w2.4 t0.16 deck0.0
 joist-solid                      373.8     756.0  -50.6% composite/joisted L4.5 w2.5 t0.16 deck
 joist-historic                   624.8    1008.0  -38.0% composite/joisted L5 w3 t0.16 deck0.02
 joist-i                          370.2    1008.0  -63.3% composite/joisted L6 w2.5 t0.16 deck0.
```

### Concrete walls: total mass against 2500 x (L x H - openings) x thickness

Over 5 % where the gross formula does not describe the element: double walls (two shells only), sandwich (two concrete leaves), facade panels (facing thickness), aerated and lightweight concrete (550 and 1200 kg/m3), corners (two legs), retaining walls (stem plus base). Spot checks: aac-vertical 0.625 x 3 x 0.2 x 550 = 206 (product 201); l-corner (1.5 + 1.3) x 2.75 x 0.2 x 2500 = 3850 (exact); fp-smooth 3 x 1.5 x 0.1 x 2500 = 1125 (product 1128).

```
  preset                          product  independent   dev
 is-wall-panel                   8400.0    8400.0   +0.0% in-situ L6 H2.8 t0.2 ins0.16 fac0.08 s
 is-wall-board                   7500.0    7500.0   +0.0% in-situ L4 H3 t0.25 ins0.16 fac0.08 sh
 is-basement                     6443.5    6474.9   -0.5% in-situ L5 H2.6 t0.25 ins0.16 fac0.08
 pc-wall                         3711.2    3712.5   -0.0% precast-solid L3 H2.75 t0.18 ins0.16 f
 pc-window                       6107.1    6102.4   +0.1% precast-solid L5 H2.95 t0.2 ins0.16 fa
 pc-door-niche                   4573.5    4699.4   -2.7% precast-solid L4.2 H2.75 t0.2 ins0.16
 pc-corbel                      13175.5   13125.0   +0.4% precast-solid L6 H3.5 t0.25 ins0.16 fa
 dw-240                          2393.0    4950.0  -51.7% double-wall L3 H2.75 t0.24 ins0.16 fac
 dw-300-window                   2747.6    6823.1  -59.7% double-wall L4 H2.75 t0.3 ins0.16 fac0
 dw-365-basement                 7811.0    7811.0   +0.0% double-wall L3.5 H2.6 t0.365 ins0.16 f
 sw-440                          6722.7    4781.2  +40.6% sandwich L4 H3 t0.2 ins0.16 fac0.08 sh
 sw-washed                       7443.8    4670.6  +59.4% sandwich L5 H3 t0.15 ins0.2 fac0.08 sh
 sw-door                         7278.3    5038.1  +44.5% sandwich L4.5 H3 t0.2 ins0.12 fac0.08
 sw-plinth                       2193.5    1485.0  +47.7% sandwich L3.6 H1.1 t0.15 ins0.12 fac0.
 fp-smooth                       1128.1    2250.0  -49.9% facade-panel L3 H1.5 t0.2 ins0.16 fac0
 fp-ribbed                       1168.9    2400.0  -51.3% facade-panel L1.5 H3.2 t0.2 ins0.16 fa
 fp-window                       1106.9    2760.0  -59.9% facade-panel L2.4 H3 t0.2 ins0.16 fac0
 aac-vertical                     200.8     937.5  -78.6% lightweight/aac L0.625 H3 t0.2 ins0.16
 aac-horizontal                   502.2    2343.8  -78.6% lightweight/aac L6 H0.625 t0.25 ins0.1
 aac-partition                     88.8     405.0  -78.1% lightweight/aac L0.6 H2.7 t0.1 ins0.16
 lac-panel                        371.4     787.5  -52.8% lightweight/lac L0.6 H3 t0.175 ins0.16
 corner-l-200                    3850.1    2062.5  +86.7% corner/l-plan L1.5 H2.75 t0.2 ins0.16
 corner-t-200                    3850.5    2750.0  +40.0% corner/t-plan L2 H2.75 t0.2 ins0.16 fa
 corner-l-short                   472.6     270.0  +75.0% corner/l-plan L0.6 H1.2 t0.15 ins0.16
 l-element-155                    650.0     383.6  +69.4% retaining/l-element L0.99 H1.55 t0.1 i
 t-element-200                   2593.6    1500.0  +72.9% retaining/t-element L2 H2 t0.15 ins0.1
 cantilever-350                 26400.0   13125.0 +101.1% retaining/cantilever L6 H3.5 t0.25 ins
 gravity-200                    15000.0    7500.0 +100.0% retaining/gravity L5 H2 t0.3 ins0.16 f
 sawn-piece                      2696.4    2700.0   -0.1% sawn L2.4 H2.5 t0.18 ins0.16 fac0.08 s
 sawn-window                     3005.2    3113.7   -3.5% sawn L3 H2.5 t0.2 ins0.16 fac0.08 shel
 sawn-bars                        722.7     720.0   +0.4% sawn L1.6 H1.2 t0.15 ins0.16 fac0.08 s
```

### Windows: glass mass against visible glass area x panes x mm x 2.5

Product panes include the 13 mm rebate cover on each side, so they are 2 to 15 % heavier than the visible area; the share grows as the pane shrinks. No pane has a solid cavity.

```
  preset                          product  independent   dev
 fixed-timber                      30.8      29.0   +6.3% area0.97 n3 t4 W1 H1.3 total43 kg/m2 3
 fixed-shopfront-aluminium         89.2      84.2   +5.9% area4.21 n2 t4 W2.4 H2.2 total133 kg/m
 fixed-industrial-steel            27.2      26.6   +2.2% area2.66 n1 t4 W1.5 H2 total61 kg/m2 2
 casement-timber                   12.2      11.4   +7.1% area0.57 n2 t4 W0.9 H1.2 total35 kg/m2
 casement-altbau                   27.7      25.2   +9.9% area1.26 n2 t4 W1.2 H1.9 total64 kg/m2
 tilt-turn-pvc                     16.0      15.1   +6.2% area0.76 n2 t4 W1 H1.3 total39 kg/m2 3
 tilt-turn-pvc-tilted              16.0      15.1   +6.2% area0.76 n2 t4 W1 H1.3 total37 kg/m2 2
 tilt-turn-timber-aluminium        46.7      43.9   +6.4% area1.46 n3 t4 W1.8 H1.4 total99 kg/m2
 tilt-turn-three-part              66.8      62.1   +7.6% area3.11 n2 t4 W2.7 H1.9 total146 kg/m
 top-hung-aluminium                10.2       9.5   +8.2% area0.47 n2 t4 W1.2 H0.7 total24 kg/m2
 bottom-hung-steel                  5.9       5.2  +11.6% area0.26 n2 t4 W1 H0.5 total25 kg/m2 5
 sliding-aluminium                 31.6      29.8   +6.2% area1.49 n2 t4 W1.8 H1.2 total58 kg/m2
 sliding-pvc-three                 49.7      46.9   +6.0% area2.34 n2 t4 W2.7 H1.3 total97 kg/m2
 lift-slide-timber-aluminium      189.7     184.2   +3.0% area6.14 n3 t4 W3.5 H2.3 total317 kg/m
 lift-slide-four                  191.0     184.3   +3.6% area9.21 n2 t4 W5 H2.4 total349 kg/m2
 box-altbau                        24.6      22.2  +10.8% area1.11 n2 t4 W1.1 H1.9 total97 kg/m2
 box-single                         7.5       6.9   +9.6% area0.34 n2 t4 W0.7 H1.1 total38 kg/m2
 coupled-timber                    19.7      18.1   +8.9% area0.90 n2 t4 W1.3 H1.4 total73 kg/m2
 roof-55x78                         3.1       2.7  +15.3% area0.14 n2 t4 W0.55 H0.78 total22 kg/
 roof-78x118                        9.7       9.0   +8.2% area0.45 n2 t4 W0.78 H1.18 total39 kg/
 roof-114x140                      30.5      28.9   +5.4% area0.96 n3 t4 W1.14 H1.4 total70 kg/m
```

Probes: `🗑️generated/masses/` (`ev.ts`, `ov.ts`, `ind.py`).
