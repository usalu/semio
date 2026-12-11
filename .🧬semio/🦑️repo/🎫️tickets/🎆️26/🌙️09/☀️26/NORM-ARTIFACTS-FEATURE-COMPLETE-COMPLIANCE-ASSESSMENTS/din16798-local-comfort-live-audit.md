# DIN EN 16798-1:2022-03 Table NA.4 — Live Local Comfort Audit

Source: [DIN EN 16798-1:2022-03 publisher preview, pp. 4–7, Table NA.4 and footnotes](https://www.normsplash.com/Samples/DIN/366818232/DIN-EN-16798-1-2022-de.pdf#page=7). Table NA.4 is a design table for local discomfort, distinct from the separate NA.4.1 hourly operative-temperature and degree-hour assessment.

## Exact edition and scope

The national annex concerns occupied zones for residence or work at low activity (1.2 met); it excludes rooms not intended for continuous occupancy or designed for another activity, including manufacturing halls and sports facilities. Its listed application includes dwellings above 250 m² per unit, administrative/office work and meeting rooms, and similar non-residential uses. NA.2 says its annex data concern category II; for other categories consult the European standard and ISO 7730. The table nevertheless displays I–III; preserve I and III published numbers as reference rows without claiming NA category-II applicability to them. Category IV has no NA.4 row: report unavailable, never infer a limit.

## Published design values

The columns are, in order, category; draught rate percent; maximum mean speed winter and summer in m/s; vertical PD percent and head–ankle air-temperature difference K; floor PD percent and surface range °C; radiant-asymmetry PD percent, then limits K for warm ceiling, cool wall, cool ceiling, warm wall.

| Category | DR % | Winter / summer m/s | Vertical PD % / K | Floor PD % / °C | Radiant PD % / limits K |
|---|---:|---|---|---|---|
| I | 10 | 0.10 / 0.15 | 3 / 2 | 10 / 19–29 | 5 / <5, <10, <14, <23 |
| II | 15 | 0.13 / 0.20 | 5 / 3 | 10 / 19–29 | 5 / <5, <10, <14, <23 |
| III | 30 | 0.21 / 0.34 | 10 / 4 | 15 / 17–31 | 10 / <7, <13, <18, <35 |

The maximum speeds assume 1.2 met, 40% turbulence, and air temperature equal to operative temperature around 20 °C winter / 26 °C summer. They are conditional design values, not universal caps for arbitrary air temperature/turbulence. Vertical difference is between 1.1 m and 0.1 m above floor. The table prints strict less-than signs for radiant asymmetry; equality fails. It prints no inequality signs next to the other numerical columns: maintain the documented implementation policy on boundary inclusivity and test equality explicitly instead of presenting it as an expressly printed inequality. Above 26 °C, higher summer speeds can be allowed if occupants directly control air speed; see footnote c and NA.4.1.4, not a blanket exception. NA.4.1.4 specifies personally controlled workplace fans and corrections 1.2/1.8/2.2 K for mean speeds 0.6/0.9/1.2 m/s, respectively; do not assume interpolated values from this table.

## Live comparison

The zone evaluator at 🧬️schema/💡️inferences/⚖️checks/🏠️zone-evaluation/🦀️.rs:523 emits a DR check and estimates local air temperature using the summer operative design temperature (lines 597–623). The ISO 7730 model at 📜️annex-parameters-and-parts/🦀️.rs:302 validates 20–26 °C, speed <0.5 m/s and turbulence 10–60%, and draught_limit_percent (line 332) selects annex/category limits; unavailable categories are explicitly handled. This is a useful estimate, not evidence that local air temperature was measured, and it does not independently check winter/summer table speed under its stated conditions. Existing humidity/draught vector tests in ⚖️checks/🧪️tests/🔬️comfort-vectors/🦀️.rs:181 exercise the DR formula and limit, not the other NA.4 criteria.

The authored spec trace 🧭️spec-trace/🔣️.json:350 names only the draught check for local comfort; the catalogue ✏️editor/📌️panels/📚️catalogue/🦀️.rs:55 exposes only draught-rate limits. The editor field metadata exposes turbulence (✏️editor/🏷️field-meta/🦀️.rs:68), and the evaluator uses zone air speed. Searches in the authored schema, evaluator and editor found no corresponding vertical air-temperature, floor surface temperature or four oriented radiant-asymmetry inputs/checks. Consequently no evidence, check result, trace row or user-facing report for those separate criteria can follow from the present model. Absence of evidence must be explicitly unavailable/incomplete rather than silently passing the local-comfort assessment. This is a static source audit, not a runtime UI verification.

## Implementable work and fixtures

Add per-zone evidence for local air temperature and seasonal/context conditions, mean speed and turbulence; distinguish measured/design data from estimated operative temperature. Add head and ankle air temperatures at the specified heights (or a traceable signed difference), floor surface temperature, and four independently identified plane-radiant-temperature asymmetries. Each should have units, input validity, applicability and separate outcomes with source, threshold, actual value, and missing/invalid evidence status in evaluator, trace, report and accessible localized editor. Avoid equating a PMV result with any of these local checks.

Language-neutral fixture matrix: category II vertical ΔT 2.99, 3.00, 3.01 K; floor 18.99, 19.00, 29.00, 29.01 °C; warm ceiling 4.99/5.00/5.01 K, cool wall 9.99/10.00/10.01 K, cool ceiling 13.99/14.00/14.01 K, warm wall 22.99/23.00/23.01 K. Radiant equalities and above fail; the other equality outcomes must encode an explicitly chosen policy as the printed table is silent. Verify I/III table reference rows independently, IV unavailable, missing inputs incomplete, non-applicable scope distinct from unknown, and source/units propagate to reports. For summer speed verify the 26 °C boundary, >26 °C without/with personal control and non-standard turbulence; never claim an unconditional NA.4 pass from a reference speed. Add independent third-party comparison where an external library implements the ISO local-discomfort calculation; direct tabular threshold fixtures need a separately maintained table oracle. These are proposed fixtures, not tests run in this audit.
