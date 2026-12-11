# 🩹 First Errors of `semio-s-artifact-procedural-3d-mutations` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:30:24Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-mesh-repair -p semio-s-artifact-procedural-3d-inferences -p semio-s-artifact-procedural-3d-schema-descriptor -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-graph-ports -p semio-s-artifact-procedural-3d-mut-generations -p semio-s-artifact-procedural-3d-mut-document -p semio-s-artifact-procedural-3d-mutations -p semio-s-artifact-procedural-3d-mut-widgets -p semio-s-artifact-procedural-3d-mut-transforms -p semio-s-artifact-procedural-3d-mut-synapses -p semio-s-artifact-procedural-3d-preview-eval -p semio-s-artifact-procedural-generation3d -p semio-s-artifact-procedural-3d-envelope -p semio-s-artifact-procedural-3d-geometry-service -p semio-s-artifact-procedural-3d-host -p semio-s-artifact-procedural-3d-geometry-phased-job-support -p semio-s-artifact-procedural-3d-geometry-construction-support -p semio-s-artifact-procedural-3d-geometry-oracle-support -p semio-s-artifact-procedural-3d-testkit -p semio-s-artifact-procedural-3d-geometry-mesh-harness`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:83)

```text
error[E0433]: cannot find module or crate `semio_s_artifact_procedural_3d_testkit` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:83:21
   |
83 |     let mut store = semio_s_artifact_procedural_3d_testkit::store_fixture::document_store(Generation3dSnapshot::default()).await;
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_s_artifact_procedural_3d_testkit`
   |
help: there is a crate or module with a similar name
   |
83 -     let mut store = semio_s_artifact_procedural_3d_testkit::store_fixture::document_store(Generation3dSnapshot::default()).await;
83 +     let mut store = semio_s_artifact_procedural_3d_model::store_fixture::document_store(Generation3dSnapshot::default()).await;
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:84)

```text
error[E0433]: cannot find module or crate `semio_plugin` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:84:223
   |
84 | ...], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
   |                                 ^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin`
   |
   = help: if you wanted to use a crate named `semio_plugin`, use `cargo add semio_plugin` to add it to your `Cargo.toml`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:87)

```text
error[E0433]: cannot find module or crate `semio_s_artifact_procedural_3d_testkit` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:87:5
   |
87 |     semio_s_artifact_procedural_3d_testkit::store_fixture::close(store);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_s_artifact_procedural_3d_testkit`
   |
help: there is a crate or module with a similar name
   |
87 -     semio_s_artifact_procedural_3d_testkit::store_fixture::close(store);
87 +     semio_s_artifact_procedural_3d_model::store_fixture::close(store);
   |
```
