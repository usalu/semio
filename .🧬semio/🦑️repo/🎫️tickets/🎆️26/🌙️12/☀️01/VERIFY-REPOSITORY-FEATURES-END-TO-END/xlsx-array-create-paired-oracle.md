# XLSX Array Creation Paired Oracle

The generic create-array-formula dispatch now uses rust_xlsxwriter to emit an array formula and range. Its synthetic zero caches are removed so the independent Calamine grid has the same uncached semantics as the subject creation. The comparator projects every formula, namespace-checked array group and range, the fullCalcOnLoad flag, and the complete resolved grid. It rejects a grid-only match with missing or different metadata. It refuses pre-existing formula elements, merged cells, unsupported cell types, missing fullCalcOnLoad, noncanonical formula strings and arrays over 1024 cells, rather than silently dropping unsupported content. The registered oracle remains classified cross-semio; no production calculation is presented as an independent source.

OpenPyXL 3.1.5 independently produced before/after packages for B2:B4 and D5. Its own reader verified the formulas and ranges, while python-calamine 0.9.1 independently confirmed identical before/after resolved grids. Both checks passed through audit-xlsx-array-create-pairs.py. The registered pair table also covers an occupied rectangle refusal. A Rust negative regression checks that an unchanged grid cannot hide a missing group, wrong formula, wrong namespace or disabled fullCalcOnLoad. Generic forward and inverse feature rows were added against the existing real workbook; they have not been executed.

Registry and Cargo.lock agree on calamine 0.36.1 and rust_xlsxwriter 0.96.0; quick-xml 0.42.0 is a direct locked dependency (0.41.0 is also present transitively). All are test-only in the oracle manifest; the oracle registry remains cross-semio and OpenPyXL remains separately registered third-party-library. Tree-sitter parsing and focused repo limits passed. The paired Rust tests and generic subject/oracle feature have not been compiled or run; the in-flight native build was left alone.

The exact Rust package/test target for the paired and negative checks is:

    repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🔮️oracles/📦️packages/🦀️rust/Cargo.toml' --lib third_party_pairs

The registered generic feature is 🧪️tests/🔀️mutate-xlsx-ecma-376/🥒️.feature, scenario IDs mutate and inverse, with create-array-formula examples. Run that generated feature in the repository test host with subject support to verify the actual dispatch and projection. The oracle normalizes to the resolved grid and specified formula/group/flag observables; it does not claim to preserve styles or other non-grid package metadata.
