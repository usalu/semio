# Unavailable energy-use intensity in run comparisons

The ledger returns `None` when total floor area is not positive, but the Results comparison previously mapped that absence to `0.0`, displaying a false zero and numeric delta. The existing report comparison now uses the same `NaN` unavailable representation already used for unpriced cost and missing weighted factors. Its number formatter and subtraction display the unavailable current value, kept value and delta as `–`. Kept and parametric journals already serialize and parse all 13 floating-point slots, and existing tests cover their NaN round trips; no schema changed.

The report native test now builds two genuine ledgers from the existing language-neutral fixture, replacing only the zone floor area with zero for one. It verifies nonzero energy, the ledger’s unavailable EUI, the available original fixture EUI, and English/German comparison current, kept and difference cells. Independent SQLite evaluated the fixture’s 55.2 kWh / 20 m² as 2.76 and the zero-area expression as NULL (`20270101T073155396Z-90907-zn3dfu`). This validates the independent arithmetic, not the native code.

The native regression and browser candidate have not run. The available system Python lacked `tree_sitter` (`20270101T073214429Z-93050-6zz0xb`), so no Rust grammar claim is made. Native compilation remains subject to ordinary capacity and source admission. The production behavior is source-derived until the actual native test runs.

The mounted report and its nine neighboring Rust grammar trees parsed in `20270101T073302478Z-98399-q3uxct`. This adds source syntax verification. The native regression still needs execution.
