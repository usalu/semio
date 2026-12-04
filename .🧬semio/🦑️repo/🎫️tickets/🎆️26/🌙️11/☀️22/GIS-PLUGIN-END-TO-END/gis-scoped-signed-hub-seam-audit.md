# Scoped Signed GIS Hub Seam Audit

Read-only source review; no production source change or build was started. This supplements hub-launch-recovery-audit.md, hub-completed-source-scope-audit.md, and stdio-deflate-test-package-runtime.md.

## Existing composition

The native binary owner at 🌎️hub/📦️packages/🦀️rust/Cargo.toml unconditionally depends on semio-hub-native-openable, whose provider reaches semio-hub-stdio-catalog. The catalog manifest at 🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml describes the full catalog, declares every artifact dependency unconditionally, and declares empty full-artifact-catalog and component-app-assembly feature lists. The router's component-app-assembly feature forwards to the catalog feature; neither changes the native roster or its unconditional Cargo dependency closure.

🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts discovers all physically present contribution owners from the component's authored artifact source roots, rejects consumer-selected features on artifact owners, and generates both selected_contributions and selected_runtime_contributions from its rows. The checked-in 🌎️hub/🧩️compositions/🗄️stdio/🤖️generated/🧩️composition/🦀️.rs contains the full catalog in both lists. The selected owner preparation is an output ownership boundary, not a way to select fewer catalog contributions.

The catalog root uses selected_contributions for the selected registry and native codec factories. It constructs the native semantic commitment from that registry and its assemblies, checks the guest descriptor against the exact compiled payload and decoded catalog, checks native codec kinds against the exact factory roster, and derives native codec receipts from the same registry. Hosted runtime contributions have their own exact commitment checks. Thus leaving the full signed guest unchanged while arbitrarily dropping native entries would fail admission or misrepresent the executable's authority.

## Missing seam

A real scoped route would need an authored, schema-defined selection and closure authority that is a distinct composition identity, carried through generated Cargo dependency regions and both native rosters; the corresponding component assembly, hosted runtime projections, exact native codec receipts and signed catalog materialization must derive from that same authority. It must also bind the normal default broker, managed release producer, source cut and executable publication proofs to this scope. The required artifact and codec closure for persisted Space/Studio Workflow, Map Editor and Viewer, and Terrain needs to be established by the actual acceptance scenarios rather than guessed. It must reject missing or extra commitments and retain signature and codec validation, cancellation, and source custody.

No existing feature or entry point establishes those boundaries. Implementing them is an architectural change across generation, guest materialization, release authority and broker, not a small safe toggle. No runtime or build acceleration claim is made; none was measured. Preserve the active trusted build and its independently owned retry.
