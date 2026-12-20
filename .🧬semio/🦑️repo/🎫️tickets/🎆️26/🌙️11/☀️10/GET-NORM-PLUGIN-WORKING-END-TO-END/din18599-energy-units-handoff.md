# DIN 18599 energy quantity and remedy handoff

Annual authored kWh quantities use Quantity::energy_kwh; specific DHW per-person annual kWh uses Quantity::power_per_person_kwh_a. The snapshot still stores its authored kWh units. The shared live numeric PreviewRemedy passes each ghost write own addressed path to the family conversion; the DIN family calls the same snapshot_remedy_value helper as apply. The helper declares exactly dhw.storageLossKwhA and dhw.distributionLossKwhA (kWh), and dhw.specificDemandKwhPersonA (kWh per person-year). Other paths return identity; choice and structural remedies are not converted.

## Files touched

- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔥️derived-balance/🦀️.rs
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔥️derived-balance/energy-units.json
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔥️derived-balance/energy-units.schema.json
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🩺️document-evaluation/💡️lighting-water-cooling-checks/🦀️.rs
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/⚖️compliance/🦀️.rs
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🩹apply-remedy/🦀️.rs
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🩹apply-remedy/energy-remedy.json
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🩹apply-remedy/energy-remedy.schema.json
- ✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/⌨️command-args-and-dispatch/🦀️.rs

## Conversion vectors

Annual kWh to SI joules: 0→0, 2.5→9000000, 1000→3600000000. Remedy SI joules to snapshot annual kWh: 9000000→2.5 for each of storage and distribution; zero remains zero. Remedy SI watts/person to snapshot kWh/(person·a): 1→8.766, zero→zero, using Julian-year conversion. The JSON fixtures and schemas capture these rows.

## Verification and next native test

Both JSON schemas and eight vector rows were independently checked with Ajv and SQLite via Node; nightly rustfmt parsed all six changed Rust files (repo run 20261220T055749009Z-15104-8f4hqw). Rust compilation and native tests have not run. The maintained Play attempt predates these edits and cannot verify them. Once native ingress is available, run focused Rust tests matching these full test-name fragments:

- derived_balance::energy_unit_tests::annual_kwh_is_reported_in_si_energy (checks crate)
- energy_remedy_tests::energy_remedies_write_snapshot_units (DIN editor)
- energy_remedy_tests::energy_remedy_preview_and_apply_use_the_same_snapshot_units (DIN editor; actual shared live dispatcher)
- dhw_remedy_inverts_profile_limit (checks compliance)

These are selectors rather than a claim of native test success. No hosted DIN integration is claimed.
