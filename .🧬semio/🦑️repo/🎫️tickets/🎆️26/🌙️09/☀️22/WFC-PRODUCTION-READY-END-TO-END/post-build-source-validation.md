# Post-build source validation plan

Wait until the selected WFC release compiler finishes. These are native-host source tests through the documented `repo cargo` shared-store ingress, not tests of the packed browser artifact. The prototype configuration selects the dev profile; existing compatible units may be reused, but the release build does not guarantee dev-profile cache hits. Commands and source ownership were inspected; these tests were not run as part of this plan. Confirm that each filtered run actually reports a nonzero test count.

```sh
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml' -p semio-s-artifact-wfc-grid2d-v1 --lib rule_edit_only_changes_supplied_fields
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml' -p semio-s-artifact-wfc-grid2d-v1 --lib rule_tile_picker_names_the_current_document_tiles
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml' -p semio-s-artifact-wfc-grid2d-schema --lib endpoint_swap_is_atomic_and_undoable
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml' -p semio-s-artifact-wfc-grid2d-schema --lib rejects_unknown_tile_and_duplicate_pair
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.toml' -p semio-s-artifact-wfc-grid3d-editor --lib a_rule_change_resolves_omitted_tiles_from_the_existing_rule
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.toml' -p semio-s-artifact-wfc-grid3d-editor --lib change_rule_keep_fixture_preserves_previous_values
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml' -p semio-s-artifact-wfc-grid2d --lib tile_raster::tests
repo cargo --store=shared --configuration=prototype -- test --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/Cargo.toml' --lib derived_child_reads_require_the_exact_store_frontier_and_genuine_operation_or_history_fold
repo cargo --store=shared --configuration=prototype -- check --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📦️packages/🦀️rust/Cargo.toml' --lib --features replay-census
```

The raster filter targets the two currently authored funding and cancellation tests. Mounted Draw routing and its end-to-end coverage are still under active development; neither the filter nor the existing browser artifact proves that integration. The PNG peer test was reported in progress but its named test was absent in the live PNG source during this inspection; verify its landed owner before running it. The Store `replay-census` feature edge was observed missing and reported to its owner; recheck it before interpreting the feature build. The bin-02 replay test exercises exact frontier and operation/history-fold handling.
