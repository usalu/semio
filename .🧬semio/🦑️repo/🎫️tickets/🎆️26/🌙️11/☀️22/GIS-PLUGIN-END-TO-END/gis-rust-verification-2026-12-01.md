# GIS Rust Verification, 2026-12-01

`repo limits --lang=en` passed for the hub and gismap workspace manifests (two manifests, two compile units). This verifies manifest limits only; it does not compile either workspace. The GIS hub compilation check is in progress in the shared Rust lane.

## Native fallback and memory investigation

The repository Cargo ingress is graph-free and permits focused native packages and test filters with an explicit workspace manifest. For example, the map window law can be run with `repo cargo --lang=en --store=shared --configuration=prototype -- test -j 1 --locked --manifest-path "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml" -p semio-s-artifact-gis-gismap --lib map_window_ownership -- --test-threads=1`. This still compiles the package and its dependency closure: filtering the test does not reduce crate compilation. The previous map lane records warden cancellations and no completed test.

The historical 4584 MB peak belongs to `semio_s_artifact_gis_gismap` itself, not the split hub or snapshot units. Its mutation derive reads workspace files not yet recorded in the input manifest, so the first compile was deemed nonportable and ran locally; the warden cancelled it above its 4096 MB final-link ceiling. The report proposes a domain split or a carving-list entry, but records neither fix. The later snapshot records and hub app/registration splits target different units, so they do not prove this hotspot resolved. A fresh measured result is needed before changing it.

The current hub composes four one-variant app dispatch enums. Four separate registration crates call the appropriate editor/viewer registration function and implement `AppCreate` using `editor_instance` or `viewer_instance`; the hub calls `registered` and adds mutation rosters. This matches the documented intended split structurally but has not been validated by compilation.

## Hub check outcome and resume

The shared `semio-hub-gis` native check was cancelled intentionally to release memory for browser acceptance after 645 units: 379 compiled locally, 216 offloaded, and 50 fetched. It reached no Rust source compiler error and did not finish, so it establishes no compile or test pass. The guard recorded one cancellation during the run, but capacity status did not identify its victim.

Resume graph-free through the repository Cargo ingress using the same shared store so completed artifacts can be reused:

`repo cargo --lang=en --store=shared --configuration=prototype -- check -j 1 --locked --manifest-path "🌎️hub/Cargo.toml" -p semio-hub-gis`

This single package includes the four app and registration dependencies and checks their composition. It is the narrowest direct continuation of the interrupted hub check, but still includes the full transitive dependency closure and is not a test. Run after the browser lane releases memory; do not run concurrently with it.

## Hub lock repair

The browser build failed during the locked unit graph because the live hub lock was stale. `repo limits --strict` passed before repair but did not detect the missing resolution edges. A lock-only `repo cargo` update was stopped while capturing a source snapshot; the live tool registry route was used instead. The offline update failed because its registry did not contain `neo4rs`; online `repo tools exec cargo -- update --workspace --manifest-path '🌎️hub/Cargo.toml'` succeeded. Comparing the complete pre-update and post-update package blocks showed one added workspace package, `semio-plugin-instance-original-typing`, and its dependency edge in four existing instance packages (app, commands, members, typed-ops); no other package blocks changed.

Live `repo tools exec cargo -- update --locked --workspace --manifest-path '🌎️hub/Cargo.toml'` succeeded with `Locking 0 packages`, proving current workspace lock resolution. Cargo metadata and tree could not run through that route because their compiler version probe hit the enforced compiler ingress guard. The browser retry must verify the exact unit graph; no full build was run here.
