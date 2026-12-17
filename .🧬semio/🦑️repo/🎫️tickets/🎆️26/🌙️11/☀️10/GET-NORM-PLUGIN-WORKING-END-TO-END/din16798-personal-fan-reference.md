# Personally Controlled Workplace Fan Reference

DIN EN 16798-1:2022-03 [NA.4.1.4 and Table NA.5](https://www.normsplash.com/Samples/DIN/182857221/DIN-EN-16798-1-2022-en.pdf) give room-temperature corrections of 1.2, 1.8 and 2.2 K for mean speeds 0.6, 0.9 and 1.2 m/s respectively when occupants personally control a workplace fan and summer room temperature exceeds 26 °C. NA.1 limits the national design basis to category II and low activity; NA.4.1.2 uses adjustable clothing in the 0.3–1.0 clo range.

An explicit fixed-HVAC choice confirms both personal workplace-fan control and adjustable clothing and persists through the existing zone string, mutation and document codecs and routes through the same PMV/local-comfort paths as fixed HVAC. The report shows only the exact published speeds for documented category II offices, 1.2 met and the stated clothing and temperature scope. It is an informational bilingual reference, does not interpolate, and does not change seasonal design or annual comfort verdicts. Other selected fan cases remain unverified. The bilingual chapter trace records this limited implementation.

The language-neutral fixture contains 14 positive and negative cases, including all three speeds, 26 °C, unconfirmed control, non-German and non-office scopes, clothing and intermediate speed. The independent SQLite oracle passed all 14 cases; pinned nightly rustfmt parsed implementation and report tests. Edited schema and trace JSON parse and contain 54 distinct corresponding trace IDs. DSL, binary, SQLite, editor undo and full-report regressions were added but not executed natively to avoid duplicating managed native work.


## Hosted editor acceptance coverage

The existing DIN browser-route suite now includes English and German personal-fan scenarios using the compliant office fixture. They select confirmed fan/clothing evidence, enter the 26 °C boundary and 0.6 m/s, expect an unverified explanation, then raise temperature to 27 °C and expect an informational 1.2 K reference. The fixture supplies German annex, category II, office use, 1.2 met and 0.5 clo. Local Bun discovery passed its independent non-hosted case (1 passed, 8 skipped); both new hosted cases were skipped because no served editor origin was configured. They require a hosted build containing VE-54 before browser behavior can be claimed verified.
