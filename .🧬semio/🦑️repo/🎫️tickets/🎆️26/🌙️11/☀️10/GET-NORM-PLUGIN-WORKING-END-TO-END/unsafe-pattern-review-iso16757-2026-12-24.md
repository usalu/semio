# 🔎️ ISO 16757: review of all checks for results on the unsafe side (24 Dec 2026)

Follows `unsafe-pattern-review-2026-12-24.md`. The values under "Before" are read from the code and calculated by hand; nothing was run. **The Rust changes are not compiled and not tested yet**: `rustfmt` parses the files, no build slot was given. The extended Python oracle meets all 93 expectations of the two case tables (`python3 iso16757-case-tables.py`). The author wrote the expected results, the oracle and the Rust code, so the hand calculations below are the independent part.

## Read

- Every check of Parts 1, 2, 4 and 5, the shared builders and the part libraries, solid volume and bounds, space envelopes, shape fingerprint.
- IFC: catalogue index, projection, byte writer, catalogue walk, property and refusal modules, catalogue download with its sorting, download pages, geometry receipt, and the three unused modules.
- Not read: the drawing (`scene`) and the windows (`handcrafted`), so point 11 is covered for report and export only; the shared STEP writer behind the STEP download; the shared `norm-compliance` crate.

## False passes, fixed in live

| # | Row | Smallest input | Before | Right |
|---|---|---|---|---|
| 1 | `2.5.3.1.overall` | union of box 0.1 × 0.1 × 0.1 and box −0.2 × 0.1 × 0.1 m, space 0 to 0.1 m | pass (the inverted box runs from 0 to −0.2 and drops out of the hull) | open, names `width` |
| 2 | same | second box with width 0 (forgotten) | pass | open, names `width` |
| 3 | same | width 0.15 m entered, bound to a property with 250 mm, space 0 to 0.2 m | pass | fail: 0.25 m > 0.2 m |
| 4 | `5.geometry.symbolicPlane` | symbol box 0 × 0 × 0, or 0 × 0.1 × 0 | pass | open |
| 5 | `4.6.3.2.explicitValue` | value blank, list `["50", ""]` | pass | open |
| 6 | `4.4.5.runtimeValue` | static property with a blank value | pass | open |
| 7 | `4.4.2.partLink`, `4.4.5.propertyKind` | blank id on both sides of the link | pass | open |

## Findings that were hidden or wrongly reported as fitting, fixed in live

| # | Input | Before | Right |
|---|---|---|---|
| 8 | 5 cm against a maximum of 40 mm | "fits" (5 < 40) | fail: 50 > 40 |
| 9 | 5 mm against a dictionary limit of 0.015 to 0.3 m | fail as "maximum exceeded" (5 > 0.3) | fail: 0.005 < 0.015 |
| 10 | text "Brass", allowed list ["Steel"] | "fits" (texts were never compared) | fail |
| 11 | range 20 to 400 against a maximum of 300 | "fits" | fail |
| 12 | series value 400 mm against 300 mm | not looked at | fail |
| 13 | dictionary without controlled lists, relationship min 3 / max 1, document without URI | both missing in the report (early return) | two fails |
| 14 | dictionary with 300 subjects and 400 relationships | rows end once 100,000 steps are used | every relationship has a row, undecided ones open |
| 15 | selection "not equal 0.05 m", value 50 mm | product selected | not selected |
| 16 | selection "not equal 50", value unknown | product selected | not selected |
| 17 | product value 50, variant value 80, condition "equal 50" | variant selected | not selected |
| 18 | part number table with two rows for DN 50, "CV50" and "CV50B" | "CV50", the first row | fail, names both |
| 19 | product shifted 0.05 m out of the overall space | not applicable | fail: 0.15 > 0.1 |
| 20 | surface with upper z below lower z | "extends along two axes" | fail |
| 21 | parts listed under a product that does not exist | "references valid" | fail |
| 22 | product index whose geometry does not exist | summary "every index leads to a geometry" beside a failing row | no summary |
| 23 | script `dn / 0.5` (too strict) | fail "divides by zero" | calculated |

Cases: `🧪️tests/🧫️fixtures/🛡️unsafe-side/🔣️.json` (40 cases, shared by Rust and oracle) and added rows in the case files of `symbolic-plane`, `controlled-values`, `property-kind` and `part-links`. Rows 14 and 23 have Rust tests only; 21 and 22 have no case yet.

**Changed meaning to know about:** a symbol that is only a line (one side greater than 0) is now open, because a forgotten side cannot be told from a line.

## IFC export: loops

No loop that can run without end. Every loop advances a cursor over a finite list or stops with an error: the walk is limited to 512 actions per call, sorting doubles its width each pass, text escaping consumes at least one character, a full page is pushed or the export stops at the size limit, and duplicates and missing references are refused before writing. No reference between products is followed, so a cycle in the document cannot reach the writers.

Slow, not endless: for one product with n properties the walk takes about 2 n² small actions (10,000 properties: 200 million). It shows progress and can be cancelled.

## Not fixed, by weight

1. Solved, see "Bound dimensions" below.
2. The IFC catalogue contains product and series values only. Values of variants (DN 50 in the demo) and values without an IFC measure are left out, and the row does not say so.
3. Solved, see "Bound dimensions" below.
4. Controlled values inside lists, in variant parameters, parameter domains and part number inputs get no `explicitValue` row.
5. The clearance row shows a gap although a dimension is 0 or negative; the volume row reports that entry.
6. Too strict: 50 (integer) against 50 (decimal) in a parameter domain; a series value does not satisfy a required property; the same subtype relationship entered twice counts as two parents; a product that only uses a cyclic assembly is reported as cyclic itself.
7. Display only: an unlimited cardinality is shown as 4294967295; a part number with letters shows 0 under "Computed".

## To run in the build slot

`inferences checks checks-common checks-part1 schema mutations examples handcrafted` and the scene crate (it uses the solid library), then the type check.

## Bound dimensions (decided by the coordinator, 24 December)

**Rule:** one geometry object serves several variants, so drawing, volume and clearance all use the **entered** dimension. Where the bound property gives another length for a variant, or none, nothing is replaced silently:

- `2.6.2.substitute` stays open and names both values and the rule; volume, clearance and overall space repeat the sentence.
- The description of the drawing and the parameter bindings in the geometry window name both values too.
- The overall space must hold the product with the entered dimension and with the length of every variant.

One function gives all of them the values: `part_2::bound_dimensions` in the model.

**Demo and `broken`:** new property `prop-width` (Width / Breite, 150 mm); the width is bound to it instead of the nominal diameter. Drawing, volume (0.003 m³) and clearance (0.05 m) keep their numbers. Changed with it: both DSL files and the `before` / `after` documents of `change-script-limits`.

**Changed expectation:** in `🌍️web-edits` the row `selection.empty` shows 550 instead of 400, because its number is the sum of all property values (400 + 150). The number has no meaning and goes with the other artificial ones.

**Start document:** `reference_fixture()` in `📸️snapshot/🦀️.rs` is corrected the same way, with the coordinator's leave (lines 81–88, 104, 147 and 164–171; `iso16757-reference-fixture.patch`). Two rows more pass on it (`propertyKind.1`, `runtimeValue….1`), because it has one property more; the test that lists the passing rows names them.

**Percentages in the geometry window** use `just_over_percent`: a failed 100.004 % reads 100.1 %, never 100 %.

The packs of `demo` and `broken` have to be printed again.
