# PDF Full Group Dependency Carve

The ticket-local `full-pdf-groups.py` prepares an additive content-addressed bundle for the existing stage. It replaces the aggregate PDF crate in the parent facade, 1.4 runtime and its editor/viewer groups, and 1.7 viewer runtime and its two groups. It retains the existing shared declaration and all twenty original app-type owners, without changing descriptors or the existing 1.7 editor carve.

The dry run verifies all fourteen exact input hashes, all twenty aggregate re-export owners, the staged declaration package, manifest syntax and every local dependency path. The independently checked bundle binds the stage metadata SHA-256 and stores before and after blobs. The longest staged target path is 255 UTF-16 code units. No stage or live source was changed and no Cargo build was run.

Before activation, recheck the stage metadata and preimages and register the original bases. Validate the managed Cargo graph, compile all three groups and the parent, compare the complete component descriptors and registrations, run the schema and codec tests, and exercise the editor and viewer switching flows. Static type-owner matching does not prove compilation, runtime behavior or memory fit.
