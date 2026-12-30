# 🔎️ Review of every check for results on the unsafe side (24 Dec 2026)

EN 1997 and EN 1995 had checks that were wrong on the unsafe side for ordinary input, although all documents and golden values were green, because the Python oracle shared the same assumption. Each norm session reads ALL its checks for the patterns below. No build is needed.

1. One value read at a middle or average position instead of the governing one (EN 1997: γ' of the layer at mid embedment).
2. A search that stops at a fixed depth, count, range or grid and can miss the governing case (EN 1997: slip circles above a soft layer).
3. A neighbour, interaction or second-order part left out without saying so (EN 1997: settlement from the neighbouring footing).
4. A demand formed by subtraction, or a factor turning negative, that falls to zero or below and counts as met (EN 1995: net area, camber, k_p).
5. A formula used outside the range of the standard (slenderness, curvature, angle, strength class, thickness) without opening the row.
6. An entered 0 treated as "not entered", or a missing entry treated as 0 or as the favourable value.
7. Only one load combination, one design approach, one direction, one sign or one end checked where another can govern.
8. A favourable action with the unfavourable factor, or the other way round.
9. Rounding, clamping (`min`, `max`, `clamp`, `unwrap_or`) that hides an exceeded limit.
10. An impossible geometry (parts that do not fit, overlap or cross themselves) that is calculated anyway.
11. Two places that show the same quantity from two different calculations (report, drawing, diagram, export).
12. One value used for both directions, or length and width swapped against the direction of the load; equal inputs in x and y hide it (EN 1998: diaphragm chord 32.5 instead of 292.5 kN, one period for x and y). Test with clearly different x and y.
13. An entered or default 0 that passes an upper limit, or a missing class that gives utilisation 0 (EN 1998: section class 0; EN 1992: moment resistance raised to 1 N·m gives 0 for a tension member).
14. An average over layers or parts where the weakest one governs (DIN 4108: f_Rsi 0.87 on average, 0.43 at the column).
15. Limit values recalled from an older edition or another row of the table (DIN 4108 Table 3; EN 1992 punching before A1:2014).
16. A group or option whose help text says the opposite of what the code does (EN 1990: exclusive action groups).
17. A check at mid-height or mid-span only, where the head, the foot or the support governs: sliding and friction belong to the section with the LEAST vertical force (EN 1996: 56 % at mid-height, 165 % at the wall head).
18. A load above an opening, or a concentrated load, averaged over the whole member instead of the strip that carries it (EN 1996).
19. Part sizes that do not follow the main size: the user narrows a flange, but the plate list, the classification or the welds keep the old width (EN 1999: 0.399 instead of 0.579).
20. A lever arm, buckling length or gradient taken from the other axis (EN 1999: bolt tension from M_z, RHS about z).
21. A shear value compared with a tensile strength without 1/√3 (EN 1999 fillet welds and plates beside welds).
22. An effective width counted per side instead of in total, a size factor held at 1, a deflection without shear (EN 1995).
23. A remedy or limit for a temperature difference written in kelvin where °C is shown (EN 1999).

For each finding: file:line, the smallest realistic input, value now, right value by hand or by an independent calculation (never by the shared oracle alone), effect: FALSE PASS / unsafe value / too strict / display only. A finding counts only with numbers. Fix the FALSE PASS and unsafe ones in live at once, in Rust and in the oracle, and add a committed case; list the rest. State which checks were read and which were not.

## Findings so far

| Norm | Worst finding | Reports |
|---|---|---|
| EN 1990 | exclusive groups reversed: 285 instead of 375 | norm-en1990-2026-12-22.md |
| EN 1992 | tension member shown 0, right 1.08 | norm-en1992-2026-12-22.md |
| EN 1994 | cantilever needs no studs | norm-en1994-2026-12-22.md |
| EN 1995 | five demands below zero | norm-en1995-2026-12-22.md |
| EN 1997 | slip circles stop above a soft layer | norm-en1997-2026-12-22.md |
| EN 1998 | diaphragm span and depth swapped, factor 9 | norm-en1998-2026-12-22.md |
| DIN 4108 | summer heat 75 % instead of 130 % | norm-din4108-2026-12-22.md |
| DIN 18599 | wrong reference value of a slab to outdoor air | norm-din18599-2026-12-22.md |
| EN 1991 | German concentrated loads and stair loads too small, terrain change interpolated | norm-en1991-2026-12-22.md |
| EN 1996 | sliding not checked at the wall head: 56 % instead of 165 % | norm-en1996-2026-12-22.md |
| EN 1999 | transverse weld does not reduce the section: factor 1.53 | norm-en1999-2026-12-22.md |
| DIN 16798 | outdoor air 201.6 instead of 288 m³/h | norm-din16798-2026-12-22.md |
| ISO 16757 | negative or missing size passes | norm-iso16757 report |

Source found by DIN 4108: Lower Saxony's gazette reprints DIN 4108-2:2013-02 in full (Nds. MBl. 4a/2015); hamburg.de publishes DIN 4108-3:2018-10. State building authorities publish the technical rules they introduce, so other norms may find primary texts the same way.
