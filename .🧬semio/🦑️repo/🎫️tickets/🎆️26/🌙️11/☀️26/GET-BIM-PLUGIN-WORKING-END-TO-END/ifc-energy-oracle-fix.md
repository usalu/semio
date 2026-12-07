# 🔥️ `export-bim-1-ifc-energy` oracle fix

## Symptom
`check` failed for `energy-2x3` and `energy-4`: "the committed table differs from the measurement of the committed file".

## Cause: the committed tables were stale, the IFC fixtures are the correct truth
- Commit `a3fa1c8d2c77` carried the `🔬️measure/energy-{2x3,4}.json` tables written by the earlier `fix3b-io` run. These contained the wrong `sl-a` U-value 0.169068596 (the `covered_by` slab-selection bug of `🌡️energy-envelope`, see `fix3b-svg-uvalues.md`).
- The exporter was then fixed (`covered_by` picks the slab that really covers the part) and the `.ifc` files re-blessed: `sl-a` is 0.169031793 again, which `fix3b-svg-uvalues.md` verified by hand (area-weighted ISO 6946 sums).
- The `.ifc` files were not touched after that, and the tables were not regenerated. The exporter source (`🚪️io/📤️export/🏗️ifc/🔥️energy/🦀️.rs`) has not changed since 2026-11-26. The exporter did not regress and the oracle measurement is not wrong.
- Second stale difference: the IFC4 file carries `Pset_RoofCommon.ThermalTransmittance` of roof `rf-bay` (0.137029013, listed in `DerivedRows`), which the writer emits for IFC4 only (`Holder::Roof(_) if schema == Ifc4`). The old IFC4 table lacked it.

## Validation
IfcOpenShell 0.8.4.post1 (independent of the writer) audits both committed files with zero problems: official Pset templates and measure types, ISO 6946 bounds, authored values kept, derived values listed, IFC 2x3 has no roof U, EXPRESS rules. Differences between old table and measurement were only `sl-a` (both schemas) and `rf-bay` (IFC4 plus its `DerivedRows` entry).

## Fix
Rewrote the two tables with the oracle's own `write` command from the committed files (same schema, nothing weakened):
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy/🔬️measure/energy-2x3.json` (sl-a)
- `.../🔬️measure/energy-4.json` (sl-a, rf-bay element, rf-bay DerivedRows)

Result: `check` exits 0, "oracle agrees (ifcopenshell 0.8.4.post1, numpy 2.5.0)".

## Open caveat
No cargo build was run; the Rust subject's own `export-bim-1-ifc-energy` run (subject role, comparing its table with these) was not executed. By the fix3b analysis it should produce these values.
