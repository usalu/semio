# Task: the ten demand faults found so far, checked in every structural norm (2026-12-22)

The first audit (`design-effects-audit-task-2026-12-22.md`) found real unsafe faults in EN 1992 to EN 1999. The same kinds came up in different norms, so each norm now checks all of them, in Rust and in the oracle. State for each pattern: does not apply (why), correct (file and line), or fixed (old and new utilisation, hand arithmetic).

1. **Relieving permanent load:** a permanent load that reduces the effect gets γ_G,inf (1.0 for STR/GEO, the EQU values for equilibrium), never 1.35. Decide per effect, not per load case.
2. **Relieving variable load:** a variable load that reduces the effect is left out (γ_Q = 0), including accompanying loads, SLS and fire.
3. **Leading action per effect:** the governing leading action is chosen separately for each effect and section (moment, shear, axial force, reaction), and for interaction checks the worst pair of values from one combination, never a mix of peaks from different ones.
4. **Support moment:** checks at supports of continuous members and cantilevers use the support moment, not only the span moment, in every stage (construction, fire, lateral-torsional buckling, shear lag).
5. **Sign:** a negative force, moment, torsion or reaction must not pass because it is below a positive limit. Compare magnitudes where the resistance is symmetric, otherwise check the other direction with its own resistance.
6. **Accidental and seismic situations:** if the document has such an action, its combination is checked, with the resistance factors of that situation.
7. **Own loads:** the member's own weight and its line loads and point loads are part of the effect, not only the largest entered value.
8. **Units:** per metre against per metre, whole wall against whole wall, characteristic against design.
9. **Load duration and category:** modification factors and ψ values belong to the actions in the combination being checked, not to the shortest or a default action.
10. **Citations:** every check of a member cites its own rows. The first check must not take them all, and a row cited after the result is built must still change its status.

**One rule:** EN 1990 owns the combination rule and publishes language-neutral vectors for patterns 1, 2, 3, 5 and 6 in the norm registry. Each norm runs its own combination against them (Rust test and oracle). A norm keeps its own code only where its standard demands something different, with the clause stated.

**Values and clauses:** nothing from memory counts as confirmed. Mark such rows `unverified`, "source not yet found".

**Missing inputs** (fields the model lacks, such as an action type for concentrated loads, a load category for connections, a load duration for panels): add the field schema-first with all counterparts, required, no silent default. If a value is not entered, the check says so instead of assuming the favourable case.

No cargo until the coordinator calls you. Do not edit the shared registry while the shared batch runs; collect the rows in a script or patch.

## The shared vectors (ready 06:40)

`✏️s/🔌️plugins/📕️norm/📇️registry/🧮️combination-vectors/`: `🧬️schema/🔣️.json` (rule, signs, units; read its description first), `🧫️fixtures/🔣️.json` (8 cases with hand arithmetic), `🔮️oracles/🐍️.py` (enumeration), `🧪️tests/🔬️unit/🐍️.py` (run it with the repo's `.venv/bin/python`). The coordinator recomputed roof uplift, cantilever and leading action by hand; they agree.

- Feed `characteristic` and the ψ values into your own combination, in Rust and in your oracle; compare `value` for max and min of every effect, the interactions and the utilisations. `traps` names the wrong result of each fault.
- The factors and ψ values are test inputs, not confirmed annex values. `accidental` uses ψ1 for the leading variable action; set your own switch for the test if your annex uses ψ2.
- Only Eq. 6.10 is covered. If your norm uses 6.10a/b, test that in your own cases. Do not compare `leading` where it is null.
- If a case does not fit your norm, say why in the report; do not change the shared file.
