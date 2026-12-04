# Held Native Renderer Tests

The sealed `bim-native-pages` test file contains `renderer_path_admission_survives_a_paid_pending_turn_and_closes` and `renderer_contiguous_restarts_after_the_old_page_result_is_retired` at lines 132 and 147. They are compiled into the `semio-renderer-wgpu-host-plumbing` library, not the `semio-wgpu-native` binary. Its own tests need no `testkit` feature switch; its manifest supplies the required dev features.

From the held checkout as the working directory, with its source seal still valid and the local admission available, run each positional Cargo filter separately:

```sh
SEMIO_OFFLOAD=never SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔧️host-plumbing/📦️packages/🦀️rust/Cargo.toml" --lib renderer_path_admission_survives_a_paid_pending_turn_and_closes -- --test-threads=1
SEMIO_OFFLOAD=never SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔧️host-plumbing/📦️packages/🦀️rust/Cargo.toml" --lib renderer_contiguous_restarts_after_the_old_page_result_is_retired -- --test-threads=1
```

Cargo permits one positional filter; `renderer_` runs a broader selection in one invocation. Verify each named case actually ran and passed, and verify the source seal before and after the normal owner preparation: snapshot mode off uses the current held files and is not by itself a source receipt. If preparation would alter the sealed checkout, use its owning snapshot/preparation procedure instead of changing its files. The shared store is eligible to reuse compatible units but the lib test crate selection differs from the native renderer binary, so the exact renderer lane is not guaranteed. `repo test-file` is the normal file-routed alternative but runs its broader owner suite and has no Rust case filter. No command was executed in this audit.
