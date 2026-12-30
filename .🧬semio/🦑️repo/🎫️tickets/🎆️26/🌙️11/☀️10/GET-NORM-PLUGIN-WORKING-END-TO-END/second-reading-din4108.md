# 📖 DIN 4108-2: second independent reading of Tables 3 and 8

Reader: the EN 1991 session, 24 December 2026. Source: DIN 4108-2:2013-02 in Nds. MBl. 4a/2015, Anlagenband (official reprint), read on the page images and against the text layer. **Part 1 was written before the registry, the code or any other DIN 4108 file was opened.**

## 1. My reading
### Table 3, minimum thermal resistance R in m²K/W (page 15, reprint page 25)
| Row | Component | R |
|---|---|---|
| 1 | walls of heated rooms to outside air, ground, underground garage, unheated rooms | 1.2 (0.55 for rooms heated to a low temperature) |
| 2 | roof slopes to outside air | 1.2 |
| 3.1 | ceiling upwards, flat roof: to outside air | 1.2 |
| 3.2 | to ventilated spaces between roof slope and knee wall | 0.90 |
| 3.3 | to unheated rooms, crawl or lower spaces | 0.90 |
| 3.4 | to spaces between insulated roof slope and knee wall | 0.35 |
| 4.1 | floor downwards: outside air, garages, passages, ventilated crawl space | 1.75 |
| 4.2 | to an unheated cellar | 0.90 |
| 4.3 | ground slab of occupied rooms, up to 5 m room depth | 0.90 |
| 4.4 | above an unventilated cavity on the ground | 0.90 |
| 5.1 | wall to a directly heated staircase, or an indirectly heated one whose other parts meet Table 3 | 0.07 |
| 5.2 | wall to an indirectly heated staircase whose other parts do not all meet Table 3 | 0.25 |
| 5.3 | top and bottom of a heated or indirectly heated staircase | as for heated rooms, no number |
| 6.1 | walls between flats and buildings, between heated rooms | 0.07 |
| 6.2 | floors between flats and between rooms of different use | 0.35 |

Next to the table, 5.1.2.2: R at least 1.75 for components below 100 kg/m². Page 16, 5.1.3: infill 1.75, mean of the whole component 1.0; roller shutter box mean 1.0, lid 0.55.

### Table 8, partial solar gain values S_x (pages 26 and 27, reprint pages 36 and 37)
| S1: night ventilation | Mass | Res. A | Res. B | Res. C | Non-res. A | Non-res. B | Non-res. C |
|---|---|---|---|---|---|---|---|
| none | light | 0.071 | 0.056 | 0.041 | 0.013 | 0.007 | 0.000 |
| none | medium | 0.080 | 0.067 | 0.054 | 0.020 | 0.013 | 0.006 |
| none | heavy | 0.087 | 0.074 | 0.061 | 0.025 | 0.018 | 0.011 |
| increased, n ≥ 2/h | light | 0.098 | 0.088 | 0.078 | 0.071 | 0.060 | 0.048 |
| increased | medium | 0.114 | 0.103 | 0.092 | 0.089 | 0.081 | 0.072 |
| increased | heavy | 0.125 | 0.113 | 0.101 | 0.101 | 0.092 | 0.083 |
| high, n ≥ 5/h | light | 0.128 | 0.117 | 0.105 | 0.090 | 0.082 | 0.074 |
| high | medium | 0.160 | 0.152 | 0.143 | 0.135 | 0.124 | 0.113 |
| high | heavy | 0.181 | 0.171 | 0.160 | 0.170 | 0.158 | 0.145 |

- S2 = a − b · f_WG: residential a 0.060, b 0.231; non-residential a 0.030, b 0.115
- S3: 0.03 for solar control glass with g ≤ 0.4, by share of area
- S4: −0.035 · f_neig for a slope of 0° to 60° from the horizontal
- S5: +0.10 · f_nord for north, north-east and north-west windows steeper than 60°, and for windows shaded by the building all the time; 0 for those windows if F_s values are used
- S6, passive cooling: light 0.02, medium 0.04, heavy 0.06
- Mass by C_wirk/A_G: light below 50, medium 50 to 130 (both included), heavy above 130 Wh/(m²K)

## 2. Comparison with the registry (done after part 1)
**All 48 registry values that come from Tables 3 and 8 and from 5.1.2 to 5.1.4 agree with my reading. No difference.** They are: 27 values of S1 for residential use, a, b, S3 with its limit g ≤ 0.4, S4, S5, and 15 minimum resistances and limits.

**The two-reading condition is met for these 48 rows.** I leave the status to the coordinator.

Corrections to the row data:
- The page numbers of the reprint are one too low: Table 3 stands on reprint page **25** (the rows I looked at say 24), Table 8 on **36** (they say 35), its notes on 37. The standard's own pages 15 and 26 are right.
- `table3.low-temperature-from` 12 °C and `low-temperature-below` 19 °C have "source not yet found". They are in the scope, section 1, page 6 (reprint page 16): low temperature means at least 12 °C and below 19 °C. That is one reading, not a blind one.

Printed, but without a registry row:
- S1 and S2 for non-residential buildings (27 + 2 values), and S6 for passive cooling.
- Table 3 rows 3.2 to 3.4 (ceilings to attic spaces) and 5 and 6 (staircases, between flats).
- 5.1.3: mean resistance of a frame component at least 1.0, lid of a roller shutter box 0.55.

**Possible false pass, for the DIN 4108 session:** Table 3 row 4.1 asks for 1.75 for a floor above a garage (heated or not), a passage or a ventilated crawl space. The input "adjacent" only offers outside air, ground, unheated space and other heated space. A user picks "unheated space" for a garage, and `table3_r_min` then asks for 0.90. A concrete floor with R = 1.0 above an unheated garage would be accepted. I read the code, I did not run it. Remedy: an own choice for garage, passage or ventilated crawl space, or a note at the field.
