# Document archive head scanner dependency

Native run 263 reported unresolved `semio_os_history_head_receiving` in the document archive load. The live `semio-plugin-document-media` manifest lacked that direct dependency despite importing the scanner crate. Its direct path dependency now points to `📡️spr/📜️history/📇️head-receiving/📦️packages/🦀️rust`; that package exists, and it exports the two types re-exported by document.

The scanner declares the repository root as its workspace, but its path is not explicitly listed in the current root member array. Cargo's handling of the in-tree path dependency and the affected locks should be verified by the coordinator's managed refresh. No Cargo build was started here. Run 263 did not establish a fresh compile result for the member-render crate.

## Dependent lockfiles

Managed Cargo refreshed the Remodel artifact, Hub, repository root, fixture-sweep and Remodel bridge. The exact local package closure from Cargo was applied to the other existing document-media consumers without changing unrelated registry versions. All 185 inventoried locks now carry the direct history-head edge. Authoritative Cargo regeneration independently matched the document, scanner, loan, retirement and media package records in the carrier probe. The warm run 270 admitted and is recompiling its dependency graph.
