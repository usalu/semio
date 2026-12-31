# Remodel component example check

The shared worktree already contained untracked authored schematic component definitions, an assembly manifest and a glTF source. They were not overwritten. The example data defines one window, door, prefabricated timber wall and ribbed plate; the two-dwelling fixture places 2, 2, 3 and 6 instances respectively. The geometry is authored box-solid schematic geometry, not a scan of physical reused components.

Added `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧱️components/🧪️tests/🟦️.ts`. AJV validates the shared manifest schema; independent `@gltf-transform/core` parses the GLB and verifies shared mesh identities, transforms, bounds and triangle totals against the language-neutral picker fixture.

`repo test-file` passed 2 tests; `repo typecheck --local --no-importers` and `repo examples verify remodel` passed. `repo limits` passed. Native `repo test-rust semio_s_artifact_remodel_remodeling_examples::examples::components::tests::assembly_reuses_the_shared_components` failed before compilation: the remodeling workspace does not declare `semio-s-artifact-remodel-remodeling-capture`, inherited by the reconstruction manifest (fleet blocker g1-m01-181). `repo format --check` could not run because the registered Prettier is absent.

In source, the subset example registry and `setActiveExample` handler include all five authored entries and materialize reusable mesh children on selection. The standalone `.dsl.semio` text for each is the demo snapshot; the selection handler adds the geometry. No browser execution or deployment was performed, so the built-in browser picker and rendered results are not verified in a running build.

The pre-existing parent ticket was already open; reopening it was refused. It remains open for the coordinating session.

## Workspace metadata follow-up

Registered the existing capture, reconstruction-ingest, reconstruction-vocabulary and thumbnail-staging crates in the Remodel workspace members and workspace dependency table. The three engine crates are also included in its compute metadata.

`repo cargo --store=shared --configuration=prototype -- metadata --locked --offline --no-deps --format-version 1 --manifest-path ✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml` succeeds. A separate metadata assertion confirms each of the four crates appears exactly once as a workspace member. `repo limits` no longer reports missing inherited workspace dependencies.

Full locked offline metadata cannot resolve the uncached crates.io `serde_json` index entry (g1-m01-191), so it does not establish that the existing lockfile is current. `repo limits` reports eight lock-to-manifest discrepancies involving concurrent changes in images, session, viewer and IO. The already-modified lockfile was not touched, and no online dependency fetch or build was started under the disk constraint.
