# DIN 4108 Modelled Drying Reserve

## Edition and delivered path

DIN 4108-3:2024-03 §5.2.3 defines a drying reserve for applicable closed timber construction. In the condensation-free case, the standard locates the applicable cold-side internal interface using the smallest difference between saturation vapour pressure and the actual vapour partial pressure. Annex A.2.6 supplies the evaporation-period boundary conditions and the one-plane calculation. [Official edition metadata](https://www.dinmedia.de/de/norm/din-4108-3/373925063), [§5.2.3 and Annex A preview](https://avadocuments2026.com/preview/din-4108-3-2024-03.pdf#page=19), [DIN NABau interpretation of applicability](https://www.din.de/de/mitwirken/normenausschuesse/nhm/auslegung-zur-trocknungsreserve-1193814)

DINA-10 now offers a model route. The user confirms the timber basis, records the element ID and identifies the layer after which the eligible cold-side interfaces begin. The calculation reads the existing homogeneous model layer stack and applies the same winter profile and recorded roof exposure as the Annex A period check. It evaluates a single eligible internal interface and shows both bordering layer IDs, the calculated vapour-pressure gap, and the annual reserve against the relevant wall or roof minimum. The existing documentation, exemption and manual balance routes remain available.

A missing site basis, missing roof exposure, unsupported stack, condensate, repeated case, ambiguous layer ID or tied minimum leaves the calculation unresolved. The modelled condensation-free route covers part of D-07. The row stays open for the remainder of the standard's applicability and evidence.

## Verification

- Exact four-file before-images were preserved and read back with SHA-256 `529d6fb6f0731a07a95693d7854b583f606d39f56ad3015f2804af5801230171` in managed run `20261213T013253522Z-60155-waheeh`.
- The production Rust selector and the independent SQLite query passed all 11 neutral pressure-profile vectors. The vectors include tied minima, condensed profiles, surface exclusion, negative and nonfinite values, malformed vectors and an exact zero pressure gap. Rust run `20261213T013326045Z-60637-e92gy7`, SQLite run `20261213T013307004Z-60287-kc0xhj`.
- Six neutral model and report cases independently passed the SQLite mass and verdict oracle in `20261213T013503522Z-61986-gje2hg`. The maintained native case covers the actual catalogue and report path, including the reported actual reserve and minimum. Managed native run `20261213T013511491Z-62079-nbquwz` is queued. A current signed browser replay remains pending.

## UI and live report follow-up

The complete selector and evaporation calculation passed eleven pressure profiles under each of three exposure modes in the extracted production Rust witness `20261213T014057982Z-3558-kie9p0`. The maintained bilingual browser suite now also opens the DINA-10 case from the supported overview section and checks the published D-07 description. It transpiled in `20261213T013817292Z-74402-rd5h35`.

The read-only audit caught two interface failures. I added the cold-side layer input to the editor's case declaration, and both the catalogue and calculated result now reject ambiguous element IDs using the same identifier counts. DINA-10 case units now declare their dependency on the element list, so an inserted, removed or renamed matching element invalidates the previously reported case result. The maintained native tests cover the input declaration, exact report values, duplicate linkage and incremental transitions. [Read-only audit](din4108-model-readonly-audit-2026-12-13.md)

The bilingual trace changes passed SQLite and all fifteen schema, emission and authored/generated equality checks in `20261213T013918918Z-78612-yv6hm8`. The reopened full trace count is 1,117 requirements and 55 open implementation gaps, with one edition-specific exclusion.

## Report unit accuracy

DIN historically stored the condensation result as a mass per unit area while tagging it as total mass. The common formatter thus showed kg even where the explanatory text and source values used kg/m². Drying reserve, condensation and evaporation capacity now use explicit `MassPerArea` throughout the shared report. The format is kg/m², and VDI's mirrored contracts and SQLite retain the distinct serialized quantity kind.

The independent JSON Schema and SQLite positive/negative check first failed in `20261213T014913230Z-30068-5i4oho`, then passed in `20261213T015106207Z-33794-ehjc0q`. Direct shared and VDI TypeScript readers passed in `20261213T015106211Z-33793-brjlfb`; the maintained VDI SQLite roundtrip covered every quantity kind in `20261213T015114128Z-33863-kosmeu` with 23 assertions. Guarded shared edits preserved and read back 18 preimages in `20261213T015038005Z-33361-f6y30r`, archive SHA-256 `db72e22535641ec83bb9948766fbddc16e231e21e4d09d5a31dbbb2d156f9de0`.

## Single interface with winter condensate

The model now reports the signed difference between the Annex A potential evaporating mass and winter condensate when the eligible homogeneous stack has exactly one positive internal condensation interface. It uses that actual interface rather than the cold-side input. The cold-side layer remains necessary for the condensation-free calculation, where §5.2.3 calls for the smallest saturation-pressure gap. More than one condensation interface, unknown site or roof exposure, ambiguous identifiers, and unsupported assemblies leave the drying-reserve result unresolved. This check is independent of the separate report on acceptable winter condensate and material durability. [DIN 4108-3:2024-03 §5.2.3](https://avadocuments2026.com/preview/din-4108-3-2024-03.pdf#page=19) · [DIN NABau applicability interpretation](https://www.din.de/de/mitwirken/normenausschuesse/nhm/auslegung-zur-trocknungsreserve-1193814)

The WUFI Bauphysik-Kalender chapter reports adding the timber drying reserve to the winter condensate before comparing with potential evaporation. Its examples independently show that 0.214 kg/m² for a shaded roof is below the 0.250 target, while 2.853 kg/m² is above it. Those examples substantiate the arithmetic and criteria, and are not presented as an exact validation of the 2024-03 full profile. [Technical example and comparison](https://wufi.de/literatur/K%C3%BCnzel%2C%20Zirkelbach%20at%20al%202022%20-%20Bauphysik-Kalender%202022%20Beitrag%20Feuchteschutz%20im%20Holzbau.pdf#page=35) · [Fraunhofer threshold guidance](https://wufi.de/download/guideline/Guideline_Infiltration_20240716.pdf#page=7)

Six independent SQLite cases `20261213T021523546Z-92300-sgzxs1` cover wall and roof pass, negative reserve, a positive reserve below the wall criterion, missing site basis and missing roof exposure. The existing native report suite now reads the same neutral cases. Source preimages are retained in the ticket. The synchronized DIN 4108 trace `20261213T021849539Z-82359-qshk9w` keeps D-07 open for the broader prescriptive assessment and explains both DINA-10 model routes through D-39. Stock trace verification passed all 15 families at `20261213T021929479Z-4940-vyfmti`.

### Two wet interfaces under Annex A.2.6.4

The model derives the first drying event from the two individual winter water masses and surface-path flows. After the first interface dries, the existing Annex A capacity function gives the remaining interface both diffusion paths for the rest of the evaporation period. If both remain wet all season, the capacity uses the two separate surface paths. Simultaneous drying before the end stays unresolved because the edition describes strict first/second drying order. The report names both interfaces and compares the signed reserve with the panel-specific threshold. D-07 remains open for its complete roof assessment.

Six neutral summer vectors cover both drying orders, remaining-wet conditions, a simultaneous case and exposure effects. The rounded Annex B example gives about 2.325 kg/m² by subtraction and serves as a numerical witness only. The standalone Rust run used the actual Annex A source and passed the independent SQLite vectors in `20261213T022709217Z-52109-eupbsy`. Five additional thermal-stack vectors exercise the maintained catalogue report and both bilingual interface names, with the independent report oracle run `20261213T022726931Z-62151-z69nl3`. Native report and current signed UI remain pending. [DIN 4108-3 catalogue](https://www.dinmedia.de/de/norm/din-4108-3/373925063). [Annex A.2.6.4 and Annex B](https://de.scribd.com/document/1041441287/DIN-4108-3).

A second standalone run verified both the six Annex A vector cases and the one- and two-plane winter-profile calculations from the report fixtures using the extracted production functions. Both tests passed in `20261213T022946985Z-246-enjfrx`. The current all-family stock trace verifier also passed following the bilingual trace update in `20261213T022833077Z-81567-dsq7ra`.
