# DIN 4108 Junction Current Owner

The previously proposed 2013 imported coldest-point comparison is already present in the current live source. Relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `🧬️schema/💡️inferences/⚖️checks/🧱️part-2-minimum-insulation/📋️scope/🌉️junction/🦀️.rs` owns the bilingual DINM-03 inputs, 2013 reference conditions, scope and location gate, and result comparison. Its parent scope module mounts it.
- `🧬️schema/💡️inferences/⚖️checks/📚️design-cases/🦀️.rs` aggregates the case and vocabulary, creates it and dispatches evaluation. It uses existing generic case text and number maps, rather than a new persisted junction record.
- `🧭️spec-trace/🔣️.json` D-44 points to DINM-03; `🧭️spec-trace/🦀️.rs` is its generated twin. The comparison is edition-limited to 2013 and does not establish 2026 conformance.
- `🧬️schema/💡️inferences/⚖️checks/🧱️part-2-minimum-insulation/📋️scope/🧪️tests/🌉️junction.json` and `junction-location.tsv` are neutral vectors; `🌉️junction.rs` exercises the public catalogue and is registered as `junction-tests` in `⚖️checks/📦️packages/🦀️rust/Cargo.toml`.

This was a read-only source inventory, not native execution or proof of a hosted result. Verify the current owner's in-flight validation before adding another implementation.

Independent SQLite in run `20261212T144248582Z-74858-zz8wk1` evaluated all five neutral factor/temperature boundary rows and all eight location/method rows against the fixture expectations. This checks arithmetic and routing, not Rust execution or the source authority. The implementation and fixtures predated this inventory; the complete 2026 revision remains unmodelled.

Scoped native validation, to enqueue behind the current cohort, is:

```sh
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📦️packages/🦀️rust/Cargo.toml' -p semio-s-artifact-norm-din4108-checks --test junction-tests junction_scenarios_and_documented_basis
```

No native job was started by this audit.
