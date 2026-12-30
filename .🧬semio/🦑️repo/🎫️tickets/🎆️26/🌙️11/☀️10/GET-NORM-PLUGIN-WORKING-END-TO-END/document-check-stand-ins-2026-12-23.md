# Hidden stand-ins in the document checks (all norms except EN 1997)

Reading only, live tree, no builds, nothing changed. Candidate list: `rustB-document-stand-ins.mjs <norm>` (if/else on an empty field, `unwrap_or`, `.max(k)`, case inputs set only when filled whose evaluator has a default).

Proof on EN 1997: finds PILE-05 `beta` 0.25, PILE-06 `nc` 9.0, `sls_02` `sigma_p` = s0 and `cs` = 0.1 cc, `gi_06` `cs` 1.0.

## Favourable

| Norm | Check | Field | Stand-in | Mentioned in row |
|---|---|---|---|---|
| EN 1993 | fatigue stress range (`stress-range-checks`) | `fatigueStresses[].thickness` = 0 | size effect k_s = 1.0, favourable for plates where the size effect applies | prints `k_s=1.000`, not that the thickness is missing |
| EN 1993 | same | `fatigueStresses[].concentration` = 0 | stress concentration k_f = 1.0 | only inside `γ_Ff k_f Δσ`; neither k_f nor its absence is named |

Both fields are bounded "from zero", so 0 is accepted. The screen labels name no default.

## Open (direction depends on the case)

| Norm | Check | Field | Stand-in | Mentioned in row |
|---|---|---|---|---|
| EN 1993 | column flange effective width (`joint-vids`, `check_flange_weld`) | `joints[].plateFy`, `joints[].columnFy` = 0 | yield strength of the connected member | no; the row shows only the ratio k |
| EN 1994 | composite beam and slab actions (`point_fraction`) | `actions[].xM` = 0 | mid-span: cautious for bending, halves the support shear of a load meant at the support | schema says "0 = mid-span", the screen label does not |
| EN 1995 | floor and bridge vibration | `dampingXi` = 0 | ζ = 0.01 | value printed, not that it is assumed |

## Cautious

| Norm | Check | Field | Stand-in | Mentioned in row |
|---|---|---|---|---|
| EN 1993 | slip resistance, categories B and C (`joint-checks`) | `joints[].frictionMu`, `slipFactorKs`, `frictionSurfaces` = 0 | 0.1, 0.1, 1 | no, and the row prints the entered zeros (μ=0.00, k_s=0.00, n=0) next to a resistance computed with the stand-ins |

## No hit found

EN 1990, EN 1991, EN 1992, EN 1996, EN 1998, EN 1999, DIN 4108, DIN EN 16798, DIN V 18599, ISO 16757, VDI 3805.

Candidates dropped after reading, with the reason:
- The 0 is refused by the input bounds, so the fallback is not reached: EN 1992 `aggregateSize` (B-09 dg 16), EN 1993 `bucklingLengthY/Z` (system length), EN 1996 concentrated `bearingAreaM2`.
- The row or a companion row says so: EN 1995 member mass (input gaps), EN 1998 bridge period, non-structural period and supported building id, DIN V 18599 substituted inputs, DIN EN 16798 missing operating record.
- The screen label declares it: EN 1990 conversion factor "0 = 1.0", influence "0 = does not reach", EN 1999 web slope "0 = 90°".

## Not covered or not judged

- A field that is empty and simply enters the arithmetic as 0 (no substitute value in the code) is not a form this search finds.
- `match` catch-alls on empty strings were not searched again.
- Not judged: EN 1993 fire `f_y` 355 MPa for a dangling member or material reference, bolt gauge = pitch when 0; EN 1994 composite slab reinforcement depth h - 30 mm (there is no document field for it); EN 1998 q = 1.5 for a building without lateral systems.
- Candidate lists were read by sampling the suspicious ones, not line by line (about 600 lines).

## Counts

| Norm | favourable | open | cautious |
|---|---|---|---|
| EN 1993 | 2 | 1 | 1 |
| EN 1994 | 0 | 1 | 0 |
| EN 1995 | 0 | 1 | 0 |
| all other 11 | 0 | 0 | 0 |
