# Norm release dependency width

The recorded locked release invocation in release-invocation.json selects exactly the six Norm component packages against the Hub workspace and wasm32-wasip2. Cargo.lock alone is an overapproximation: it includes optional, target-specific and development edges. The following edges are corroborated by ordinary, unconditional production dependencies in the cited manifests, without enabling a test feature.

## Shared exchange path

Each of the six component manifests depends on its corresponding extension library, and each extension library directly depends on semio-s-plugin-norm-app-surface. Representative manifest paths, relative to repository root:

1. 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧩️component/📦️packages/🦀️rust/Cargo.toml → 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/📦️packages/🦀️rust/Cargo.toml → app-surface.
2. ✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/📦️packages/🦀️rust/Cargo.toml → app-surface-live-editor and viewport3d, unconditionally.
3. ✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🎛️live-editor/📦️packages/🦀️rust/Cargo.toml → semio-s-plugin-norm-exchange, unconditionally. Its separate compliance-testing feature adds test libraries, but is not needed for this path.
4. ✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🔀️exchange/📦️packages/🦀️rust/Cargo.toml → CSV, TSV, XLSX, DOCX and PDF artifact crates in normal dependencies. Its stated purpose includes those import/export formats. This is a concrete path for much of the StdIO build even when only Norm components are selected.

## Product-data geometry path

🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📇️product-data/🧩️component/📦️packages/🦀️rust/Cargo.toml → 🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📇️product-data/📦️packages/🦀️rust/Cargo.toml → ✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml → semio-s-artifact-stdio-step-geometry and semio-s-spatial-kernel-semio-session, both normal dependencies. The locked STEP geometry package includes semio-framework-3d-brep-engine and many other 3D packages; confirm target/feature details with Cargo metadata before attributing an individual downstream unit. ISO editor registers STEP and IFC geometry export commands, so blindly removing its geometry support would change capabilities.

## Composability and limits

The group lifecycle roster at 🌎️hub/🧩️compositions/📕️norm/🧪️tests/♻️group-lifecycle/🔣️.json lists six independent component owners. Each referenced committed JSON descriptor omits dependency fields entirely; none declares another plugin dependency. This is absence in the authored descriptors, not proof about a newly built guest descriptor or a complete runtime lifecycle. Shared Rust implementation dependencies and shared compilation cost do not themselves create plugin-to-plugin load dependencies. The split independent ownership can therefore coexist with broad builds.

No small safe reduction is established. Separating optional exchange or geometry capabilities would require a designed interface and behavioral regression coverage for import/export and geometry, plus an independent dependency-closure oracle; simply deleting dependencies would remove supported functionality. No Cargo tree, build, or workload was started for this investigation. The evidence does not rule out concurrent jobs also compiling similar crates, or establish which process emitted every observed unit.

## Independent work retained after the release diagnostic

The current release is using `--keep-going` after the derived-store error. A locked-manifest read overapproximated by package name, merging versions and counting optional, platform and development paths. It found both the derived-store owner and the StdIO PDF font model in each of the six Norm closures (`20261229T193353249Z-92583-ma2km2`). The PDF font model's own conservative closure has no path to the replication facade that now forwards the missing type (`20261229T193342244Z-92037-a633eu`). The actual release journal independently shows the PDF font model compiling after the error. This gives a concrete cache-warming reason to let the current compiler finish. It does not bound the number of active Rust units or verify final component bytes.

A planned target-filtered `cargo tree` read sought a separate 1,549 MB reservation. It was cancelled in admission to preserve the existing verification work (`20261229T193304642Z-90382-kiskz9`, exit 130). No Cargo tree result is asserted here.
