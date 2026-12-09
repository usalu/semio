# 🩹 First Errors of `semio-renderer-wgpu` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T18:35:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1 -p semio-renderer-wgpu-host-base -p semio-renderer-wgpu-shell-state -p semio-renderer-wgpu-ui-engine-focus -p semio-renderer-wgpu-frame-job -p semio-renderer-wgpu-icon-host -p semio-renderer-wgpu-scene-text-vfs -p semio-renderer-wgpu-shell-doc-open -p semio-renderer-wgpu-shell-docs -p semio-renderer-wgpu-surface-lane -p semio-renderer-wgpu-shell-directory -p semio-renderer-wgpu-shell-vocab -p semio-renderer-wgpu-kernel-protocol -p semio-renderer-wgpu -p semio-renderer-wgpu-runtime-mailbox -p semio-renderer-wgpu-mailbox-core -p semio-renderer-wgpu-scene-feeds -p semio-renderer-wgpu-render-snapshot -p semio-renderer-wgpu-frame-presentation -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-canvas2d-host -p semio-renderer-wgpu-ui-engine-dump`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:9)

```text
error[E0425]: cannot find function `original_native_source_test_guard` in the crate root
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:9:110
  |
9 | ....into_inner());let _source=crate::original_native_source_test_guard();
  |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in the crate root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:44)

```text
error[E0425]: cannot find function `original_native_source_test_guard` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:44:110
   |
44 | ....into_inner());let _source=crate::original_native_source_test_guard();
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in the crate root
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:69)

```text
error[E0425]: cannot find function `original_native_source_test_guard` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:69:110
   |
69 | ....into_inner());let _source=crate::original_native_source_test_guard();
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in the crate root
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:95)

```text
error[E0425]: cannot find function `original_native_source_test_guard` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:95:107
   |
95 | ....into_inner());let _source=crate::original_native_source_test_guard();
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in the crate root
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:133)

```text
error[E0425]: cannot find function `original_native_source_test_guard` in the crate root
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/📚️library/../../../🧊️renderer/📥️mounts/🌱️wp1-foundation/🧪️test-hosts/🔬️renderer-io/../../../../../../../🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🦀️.rs:133:107
    |
133 | ...into_inner());let _source=crate::original_native_source_test_guard();
    |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in the crate root
```
