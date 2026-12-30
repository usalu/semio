# Task: no check may use characteristic loads as design loads (2026-12-22)

EN 1993 found this in its plate and anchor-shear checks: they took the largest characteristic load-case force as the design force, without the EN 1990 factors (30 kN instead of 75.5 kN at `joint-j1`). Both Python oracles had the same fault, so no test noticed. See fixes 15 and 16 in `norm-en1993-2026-12-22.md`.

1. List every place in your norm that reads load-case or action rows directly (forces, moments, reactions, stresses), in Rust and in the oracle. For each: file and line, which check uses it, and whether the value is combined for the right design situation (persistent, accidental, seismic, fire, SLS) before it is compared with a design resistance.
2. Fix each place where a characteristic value meets a design resistance, in Rust and oracle, using the combination your other checks already use. Derive the oracle from the standard, not from the Rust code.
3. The opposite is a fault too: a value entered as a design effect must not be factored twice.
4. For each fix add one outcome row or Rust test where the old code passes and the right one fails, or where the utilisation clearly differs. Work out its expected value by hand and write the arithmetic into your report.
5. Cite the action factors exactly where the check's own calculation, or the combination it uses, reads them.

No cargo until the coordinator calls you. Report counts: places read, faults found, statuses changed. "None found" needs the list of places read.
