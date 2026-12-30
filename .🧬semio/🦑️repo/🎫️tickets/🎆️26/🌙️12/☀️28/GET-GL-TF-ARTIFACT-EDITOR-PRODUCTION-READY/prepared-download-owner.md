# Prepared download source owner

`semio-plugin-decl-media` mounts missing sibling `📜️declaration/🎞️media/📤️prepared-download.rs`. A live implementation exists at `🔌️plugin/📤️prepared-download.rs`; plugin root currently mounts and exports it. It imports the media crate for its output types, so mounting that exact file in the media crate unchanged would create a self-reference.

The media crate already depends on all of that file’s external crates (`semio-framework`, `semio-framework-job`, `semio-framework-value`) and itself defines `ArtifactDownloadOutput` and `ArtifactOutputChunks`. Moving the one implementation to its declared media location, using `crate` for those two types, and re-exporting that same type from plugin root introduces no new Cargo dependency edge. This is a source-level DAG assessment, not a compile result.

Exact Rust symbol users found: CAD native BREP export, ISO16757 download pages, and the plugin prepared-download tests; both user modules import through `semio_plugin::app`. The exact missing sibling and media parent were unclaimed in the live claim snapshot. Preserve the existing single type identity and run its fixture plus downstream checks after the owner lands the change.

## Source boundary follow-up

No verified duplicated algorithm was found that safely removes 60 active lines. The writer fills and seals output pages; `original-download-custody` consumes a claimed download and has different lifecycle responsibilities. An exact-byte scan across plugin Rust source found no duplicate media implementation. A possible architectural owner split is the `📥️original-media` picker/ingress module and its children into a lower crate with a wrapper named `original_media`, re-exported by media. Its `crate::` references observed are to that own wrapper; its nested `super::super` references remain within that module. This candidate would remove far more than the stated boundary excess from the media crate but requires full dependency, visibility, source-boundary and type-identity verification before adoption. It is not a demonstrated no-risk consolidation, and no files were changed.


The move is implemented. Media declaration owns the only prepared-download implementation and its original Rust tests. The plugin app vocabulary re-exports that same type. The producer's existing callback and ownership interfaces carry through the move.

The merged source exceeded the existing WASI limits at 4,051 active lines and 262,815 bytes. Picked-file ingress already had its own module family and uses only lower-level dependencies. It now has its own `semio-plugin-decl-media-ingress` package. The declaration re-exports the existing module, and the original source files and test fixtures stay in their domain tree. The media and ingress preflights passed at 1,539 and 2,516 active lines, and 122,621 and 140,304 bytes. TOML and dependency records matched in both manifests and all three existing workspace lock files. Scoped Rust syntax and whitespace checks passed. Cargo and native tests are still awaiting the next admitted current-source run. Fleet blocker `g1-m10-1077` records the failure for the exact retry.

## Live split review

The three active root, `✏️s`, and `🌎️hub` lockfiles contain the media-to-ingress edge and matching ingress dependency lists. The ingress source’s direct `semio_*` references match its manifest; outside callers inspected use public re-exports. Actual native compilation remains pending.

At 02:35 UTC the live plugin root still mounted its old prepared-download implementation while media also mounted the moved implementation. This creates two Rust types. The old implementation still mounts its test under `🧪️prepared-download/🦀️.rs`, which is absent after the test move, so root unit-test compilation would fail. Verify replica settlement before correcting the old mount and preserve one shared re-export. This is a live-tree observation, not proof of the contents of another frozen cut.


A later replicated SDK edit carried updated metadata budget quotes and restored the old mount while the split was landing. The current media implementation includes those newer quotes and partial-work receipt behavior. The duplicate SDK mount was removed again, leaving a single SDK re-export of the media type. A fresh live source check confirmed the one implementation and one re-export at 02:36 UTC. Rust syntax checks passed after the reconciliation. The local release and staged checkout verification still await the governed build.

## Later live source recheck

At 02:37 UTC the old plugin-root prepared-download mount had disappeared and the plugin re-exported the media type, resolving the earlier live duplicate observation. All literal Rust `#[path]` mounts within ingress and the glTF package resolved locally; the ingress direct semio crate imports matched its manifest, and the three active lock edge lists agreed. This bounded scan does not verify a frozen source receipt or Rust types; native compilation is still required.
