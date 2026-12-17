# DIN 16798 Residential CO₂ Source Verification

EN 16798-1:2019 Table B.12 gives living room / bedroom CO₂ increments above outdoors of 550 / 380 ppm (I), 800 / 550 ppm (II), and 1350 / 950 ppm (III and IV). Its note uses occupant emission rates of 20 / 13.6 L/h respectively. The [available standard text](https://www.scribd.com/document/1060733568/BS-EN-16798-1-2019-2025-09-15-01-30-00-PM) and independent [published corrigendum](https://static1.squarespace.com/static/5535501de4b0b3c77cb11d63/t/67d244bc752b99660cd547e1/1741833404867/Sekhar_et_al-2021-B%26E-Bedroom%2Bventilation%2C%2BReview%2Bof%2Bexisting%2Bevidence%2Band%2Bcurrent%2Bstandards%2B%28Corrigendum%29.pdf) agree for categories I–III. Annex B is informative, and the code scopes these numbers to the EN basis; the German residential basis remains unresolved.

The current implementation already has explicit living and bedroom choices, unknown-room handling, neutral vectors, and room-specific CO₂ calculations. Its Method 2 ventilation report cited Table B.9 while using B.12; the citation was corrected to B.12 and the existing compliance test extended to assert it.

Validation: repo test-file dry-run resolved the compliance test to the DIN 16798 Cargo library suite. The suite itself was not run because its preparation budget is two hours and this task was constrained to light checks.
