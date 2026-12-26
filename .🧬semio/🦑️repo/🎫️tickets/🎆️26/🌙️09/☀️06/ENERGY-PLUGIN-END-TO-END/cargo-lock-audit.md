# Hub Cargo lock audit

`repo limits '🌎️hub/Cargo.toml' --json` reports four stale lock edges: mesh export and mesh import each depend on `semio-s-artifact-stdio-dxf`; drawing export depends on `semio-s-artifact-stdio-dwg-snapshot-objects` and `semio-s-artifact-stdio-dwg-snapshot-objects-entities`.

The diagnostic prescribes `repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path 🌎️hub/Cargo.toml`. The `repo dependencies lock --help` example refers to package.json and does not establish Cargo coverage. The Cargo build help states that dependencies are locked and that release selects the optimized release profile. The fleet Cargo build route returns named wasm artifacts with verified hashes. No documented `fleet cargo carried` operation was found in the CLI help or MCP catalogue; its suitability as a source-cut fallback remains unverified.

After fixing the lock, the optimized local build route is `repo cargo build --configuration=release --target=wasm32-wasip2 --packages=semio-hub-energy-component 🌎️hub`.

The repository operation registry does declare the CLI operation cargo carried with --source, --action=build, --configuration=release, --target, --packages and --output. Its checked-in parser test covers the workspace argument and artifact return. It carries a content manifest and packs through the fleet store, so its availability still depends on a readable store and a serving worker. No carried remote build has been verified here.

The scoped dependency-store command completed. Afterward the Hub Cargo lock still contained all four obsolete edges, confirmed against the three current Cargo manifests. The dedicated Cargo generate-lockfile request uses the Hub manifest directly. Locked metadata was cancelled before it consumed another grant against the known stale graph and will be run after regeneration.

Cargo completed the dedicated offline regeneration on run 20261226T160433905Z-7586-sh3yld. A direct comparison against the live manifests confirmed that the two obsolete drawing export edges are gone. The mesh import and export manifests restored their DXF declarations during the shared-worktree update, and the regenerated lock contains both matching edges. The optimized local component build was submitted against this regenerated graph and reached generated-source preparation before waiting for compiler admission.
## XLSX overlap path repair

The focused geometry test reached Cargo and stopped while resolving the absent manifest for `semio-s-artifact-stdio-xlsx-base-rectangle-overlap`. The XLSX workspace listed the original path, the vocabulary library re-exported its crate, and the implementation and tests remained under the overlap folder. Both the Hub and XLSX locks already listed the package with its two dependencies. The restored manifest and vocabulary dependency match those entries exactly. Independent TOML parsing verified the workspace, package, library source and dependency paths. Locked XLSX `cargo metadata --no-deps` enumerated the restored package. The focused geometry retry cleared this path and reached source generation. Compilation of the geometry change is still pending.

A separate local TOML audit located every explicit workspace member manifest and local workspace dependency manifest across the two workspace declarations, 929 paths for Hub and 73 for XLSX. The full locked Hub metadata command remains in managed host admission.

