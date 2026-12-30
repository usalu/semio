## Questions that need a judgement, not only a comparison

Here the text has to be read and somebody has to say what it means. The values themselves are in the lists further down.

### Decisions that need no standard

1. **Does the official text of a law count as proof?** The statutory numbers of the German building energy law were compared on 23 December with the official text (gesetze-im-internet.de/geg). The program's rule accepts only software libraries as proof. With "yes", 19 values can be marked verified, and two checks of DIN V 18599 (heat loss through the envelope, mean U-values) can pass or fail.
2. **May the primary energy check stay open for every building?** The program's simplified balance leaves out parts of the legal reference building. The alternative is to complete the reference building first.
3. **Is a value found only in a software library good enough to report "passed"?** See the section on values already marked verified.

### Compare these first: a wrong reading can be on the unsafe side

1. **EN 1998-1, 4.3.3.2.4(2), torsion factor 0.6 or 1.2.** Does 1.2 (doubled accidental eccentricity) for an analysis with two planar models also hold for a plan that is symmetric in stiffness and mass? If yes, the storey shears of symmetric plans are up to 19 % too small today. Also: is x measured from the centre of mass without the accidental eccentricity, and is there any limit on the factor or on x? So far: memory only.
2. **EN 1992, default values for inputs the user leaves empty** (about 250 pairs of check and input, judged from memory, table "Valid fallback values" in `norm-en1992-2026-12-22.md`). Most important: 6.4.3(6), the fixed punching factor holds only for braced frames whose adjacent spans differ by at most 25 %, and the program does not ask for this; 5.4 to 5.6.3 with the German annex, the limit of x/d for continuous members.
3. **EN 1991-3, crane test loads:** are the factors 1.1 and 1.25 assigned to the static and the dynamic test the right way round? The program and its comparison program disagree. No verdict depends on it yet.

### Does a clause exist at all?

The program computes these but shows them as open or as information, because nobody found the clause that would make them a requirement. Answer "yes, clause ..., limit ..." or "no".

| Standard | Question |
|---|---|
| DIN 4108-2 / 4108-6 | Does any clause limit the U-value itself, or only the thermal resistance of Table 3? The program derives the limit from Table 3. Is the resistance in Table 3 meant without the surface resistances? |
| DIN 4108-2 | Must the opaque parts of a zone together lose no more heat than at the Table 3 resistances? |
| DIN 4108-2 / Beiblatt 2 | Must the U-value plus the share of the thermal bridges stay below the limit of Table 3? |
| EN 16798-7 | Does any clause cover cellar ventilation? |
| EN 16798-1, B.2.2 | Does the adaptive comfort model require a room without mechanical cooling? |
| EN 16798-3 | Is there a specific fan power limit per class 0 to 7, and does class 7 have an upper limit at all? The 2017 edition was replaced in 2025, so look in both. |
| EN 1999-1-1, 7.2 | Does it set a stress limit for serviceability, and does it ask for the frequent combination for connections? |
| EN 1998-1 | Is there a number for the change of stiffness and mass between storeys (4.2.3.3(3)), a largest compression reinforcement ratio or confinement ratio of beams (5.4.3), a largest period compared with the estimate (4.3.3.2.2)? |
| EN 1998-2 / -5 | Is there a least ratio of isolated to fixed period, a least ratio of foundation to soil stiffness, a displacement limit for tied foundations? |

### How is a clause to be read?

| Standard | Question |
|---|---|
| EN 1992-1-1, 7.3.1(5), Table 7.1N and German annex | For which exposure classes is decompression required, and under which load combination? |
| EN 1993-1-3, 5.4 | Is flange curling above 5 % of the section depth a failure, or only something to take into account in design? |
| EN 1995-2, Annex B | Is half or the total deck mass used for the pedestrian acceleration? The program uses half; with the total mass its results are twice too high (safe side). Also check the group factors 0.23 and 0.18. |
| EN 1995-2, Annex A | Which formula uses the coefficients a and b of Annex A, and which values does its table give for bending, shear and connections? The program labels both as Annex A values but calculates log N_R = a − b·log Δσ with the stress range Δσ in N/mm². Please note: the formula with its number, whether it contains the stress ratio R = σ_min/σ_max and the ratio to the characteristic strength instead of Δσ, where β stands in it, the values of β, and the table with a and b. |
| EN 1995 | May nails in timber denser than 420 kg/m³ be covered by a factor 1.5 on all spacings? |
| EN 1990, A2.4.4 | Which clause holds the railway deflection limit L/600: A2.4.4.3 (cited) or A2.4.4.2.3? |
| EN 1999-1-1 | Is block tearing clause 8.5.2.2 or 8.5.2.3? Which clause holds the deflection rule (7.2.3 is used for vibration elsewhere)? |
| EN 1998-1, 4.2.3 and Table 4.1 | What may be done with irregular buildings: which model, method and behaviour factor, and the factor 0.8 for buildings irregular in elevation? |
| EN 1998-3, A.4.4.4(2) | Is the factor for rounded rectangular sections 2R/D, with D the larger side? |
| EN 1997-1, section 11 | The program's three-dimensional slope check is its own simplification. Is that acceptable as information, and may friction on the end faces be left out? |
| DIN 4019 / EN 1997-1, Annex F | Down to which depth does a neighbouring footing count towards the settlement? The program counts it down to twice its own longer side, which is our assumption without a source. |
| DIN 4108-2, 6.2 | Does the minimum surface temperature factor 0.70 remain when the room is drier than the standard climate? |
| DIN 4108-3, Annex A | May the period method be applied section by section to layers made of segments? |
| DIN 4108-2, Table 3 | Which mass counts for the 100 kg/m² boundary in a layer made of segments? |
| DIN 4108-10 | Is the order of the compressive classes dk (none), dg, dm, dh, ds, dx (extremely high), and which minimum class does each application need? |
| DIN 4108-10, property classes | Which property do `tk` and `tf` describe: tensile strength, as the program has it, or deformation? If deformation, which are the tensile classes (`zk`, `zg`, `zh`?), and is there a `tl`? Do `dg` (compression) and `sk` (acoustics) exist? The pickers do not offer them. |
| DIN 4108-10, application types | Do PW (wall against soil), PB (under the floor slab), WTR (wall between rooms), WTH (between party walls), WZ (cavity of a two-leaf wall), WAA (behind waterproofing) and DI (from below) mean what the program assumes? |
| DIN EN 16798-1:2022-03, National Annex, NA.1 with NA.4.1.1 to NA.4.1.3 | Does the hourly temperature assessment (NA.4.1.1 to NA.4.1.3) also apply to rooms with mechanical cooling, or only to rooms without? NA.1 seems to make no distinction, while Tables NA.2 and NA.3 are headed for mechanically heated and cooled buildings. The planned program change assesses a cooled room by both the fixed limits and the hourly record. So far seen only in an excerpt republished by a reseller. |
| DIN EN 16798-1:2022-03, National Annex, NA.4.1.1 to NA.4.1.3 | Over which outdoor temperature does the German comfort band run: the hourly mean or the running mean of several days? And its values: 22 °C up to 16 °C outdoors, rising to 26 °C from 32 °C, ±2 K? The program uses the hourly mean. So far seen only in an excerpt republished by a reseller. |
| VDI 3805 Blatt 1 | How may the date of the data file relate to the correction date: up to twelve months newer, or not newer at all? |
| VDI 3805 | Are sheets 11, 14, 44, 45, 50, 51, 52, 54, 55 and 99 published at all, and under the titles the program uses? Sheets 50 and 52 seem to cover the same products as 16 and 19. |

### EN 16798-1: questions with written answers expected

The exact questions for dwellings (carbon dioxide emission per person in living rooms and bedrooms, airflow while the dwelling is unoccupied) are in `norm-din16798-2026-12-22.md`, "Needed to decide patches 02 and 03".

Longer reading lists by clause number (not repeated here) are in the sections "To confirm in print" of the files `norm-*-2026-12-22.md`, in particular EN 1993, EN 1994, EN 1996, EN 1997, ISO 16757 and VDI 3805.
