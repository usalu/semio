# Design-case inputs without a range that drive loops, 23 December

For after the build pause (rule 6 of `unbounded-loops-audit-2026-12-23.md`). Done by reading the live tree; nothing was run and nothing was changed.

## Result

One input needs a declared range or a guard.

| Norm | Input | Site | Effect | Proposal for the norm's session |
|---|---|---|---|---|
| EN 1996 | `flanges` (no min, no max in the input table) | `🧬️schema/📇️masonry-catalogue/🪵️shear-and-lateral/🦀️.rs:40`, `vec![f64::INFINITY; c.o("flanges", 2.0) as usize]`, used when `flange_len_m` is absent | 1e9 allocates about 8 GB; no check seen in the function | Require a whole number in a range of our model (the row describes flanges of one wall) and say so in the text |

## Read and found bounded

| Norm | Keys | Bound |
|---|---|---|
| EN 1991 | carriageway width, `rail_hslm_b_count` | `lanes_beyond_model` gate and `MOST_NOTIONAL_LANES`; count checked 10 to 20 |
| EN 1992 | `steps`, `kappa_points`, `bisect`, point series | `whole(.., model_range::*)`; series are as long as what was entered |
| EN 1995 | `n_layers`, `n_braced`, `n_panels`, `n_parts`, `rows`, `n`, `bays`, pattern columns and lines | clamps in the scene; the CLT and fire check loops stop at the first missing `t{k}`, `o{k}` or `h{k}` |
| EN 1997 | `dynamicTestCount`, wall `h`, seepage `t` and `d`, pile `m` and `n` | `SERIES_LENGTH`; `HIGHEST_SCANNED_WALL_M`; cell clamps; closed form |
| EN 1990, EN 1993, EN 1994, EN 1998, DIN 4108 | none found | fire durations capped or taken from a rating enum |

## Seen on the way, not design-case inputs

- EN 1992 punching scene (`🎬️scene/🕳️punching/🦀️.rs:181`): `for k in 0..sr.count` over the stored stud rail count; I found no upper limit for it, and it is not in the loop audit.
- The other stored artifact fields that size loops are in `unbounded-loops-audit-2026-12-23.md`.

## Limits of this read

Candidate files were those that name an input without a range; a value passed into a helper file under another name is found only where I followed it. `while` loops whose step depends on an input were not searched separately. DIN V 18599, DIN EN 16798, VDI 3805 and ISO 16757 have no design-case loop site in the candidate list. `rustB-driving-inputs.mjs` (a value trace over all sources) has never completed and can check this once runs are allowed.

## Rule: a design case offers every input it uses

Decided by the coordinator on 23 December, for all norms.

1. The entry lists every input its evaluator reads, including the ones read through a shared helper.
2. While one of them is missing, the case stays open and names it. No hidden default, not even a cautious one.
3. The inputs of an additional check belong together: the first one entered asks for the others.
4. A value the wall or building model has no field for is stated by the document case itself, so it is visible as an input.

**Example, EN 1996 M-20 (shear wall).** The evaluator read `material`, `mortar`, `group` and `gamma_m`, but the entry did not offer them. Every case was therefore calculated with clay, general purpose mortar, group 1 and the safety factor of class 1, and nothing on the screen said so. Now the four are offered, and an M-20 case without `material` shows "missing input material".

**Finding such cases**, from the repository root:

```bash
.venv/bin/python3 -B .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/design-case-hidden-defaults.py en1996
```

It prints two kinds of line: "reads but does not offer" and "replaces when empty". EN 1996 in live: 41 lines. With `en1996-inputs-and-support-sides.patch`: 2, both optional details that only the document fills in (`col_a_side_m` and `col_a_other_m` in M-43, `face_m2` in M-50).

First count in the other norms, not read by hand:

| Norm | Entries | Lines | Use of the script |
|---|---|---|---|
| EN 1990 | 30 | 15 | works |
| EN 1991 | 113 | 51 | works |
| EN 1997 | 74 | 47 | works |
| EN 1993, EN 1994, EN 1998 | 36, 18, 66 | one per entry | it does not find the evaluators; adapt the pattern for `bodies` |
| EN 1992, EN 1995, EN 1999, DIN EN 16798, DIN V 18599, ISO 16757, VDI 3805 | 0 | 0 | it finds no entries; this is **not** a clean result |

DIN 4108 was not tried. The script sees only direct reads and the four helpers in `SHARED`; add the helpers of your norm there. It does not see a match arm that turns an unknown value into a default.

**Test worth copying:** `no_design_case_hides_a_default` in the EN 1996 catalogue tests. It removes each input of each complete case in turn. Afterwards either whole rows are gone and the rest keep their values, or the case is open and names the input. Not compiled yet.
