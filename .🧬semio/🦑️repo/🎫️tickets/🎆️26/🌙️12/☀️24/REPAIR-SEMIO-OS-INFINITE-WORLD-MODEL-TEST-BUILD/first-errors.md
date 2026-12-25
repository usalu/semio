# 🩹 First Errors of `semio-os-infinite-world-model` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m20 at 2026-12-24T10:49:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-blob-port -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge -p semio-os-infinite-world-host -p semio-os-infinite-world-model -p semio-os-infinite-world-components -p semio-os-infinite-world-scene -p semio-os-infinite-world-cursors -p semio-os-infinite-world-handle-drag`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs:685)

```text
error[E0425]: cannot find function `world_instance_batch_runs` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs:685:35
    |
685 | ...   let runs: Vec<[u32; 2]> = world_instance_batch_runs(&changed, case["count"].as_u64().unwrap() as u32).into_iter().map(|run| [...
    |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
  3 + use semio_os_infinite_world_model::world_instance_batch_runs;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs:689)

```text
error[E0425]: cannot find function `world_instance_batch_runs` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs:689:16
    |
689 |     assert_eq!(world_instance_batch_runs(&everything, 10_000), [0..4_096, 4_096..8_192, 8_192..10_000]);
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
  3 + use semio_os_infinite_world_model::world_instance_batch_runs;
    |
```
