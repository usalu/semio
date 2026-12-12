# OS config codec test route

Both modified Rust unit tests are mounted by the library `semio-os-config-tests-1`, whose manifest is `🧰️framework/🛍️products/💻️os/🎚️config/🧪️tests/🌈️companion-1/📦️packages/🦀️rust/Cargo.toml`. The normal narrow `repo test-rust` selectors are:

```text
semio-os-config-tests-1::opening_config::mutations::admit_local_document::tests::the_catalog_round_trips_through_its_json_projection
semio-os-config-tests-1::opening_config::mutations::attach_local_folder::tests::the_bindings_round_trip_through_their_json_projection
```

The managed selector groups same-crate requests into one Cargo test invocation unless explicitly disabled. An alternative single Cargo filter is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '🧰️framework/🛍️products/💻️os/🎚️config/🧪️tests/🌈️companion-1/📦️packages/🦀️rust/Cargo.toml' -p semio-os-config-tests-1 --lib round_trip`, which may run additional matching tests. These routes were not executed here. The companion enables `semio-os-config/testkit` and several testing dependencies, so source inspection cannot guarantee its memory, runtime, warm-lane reuse, or absence of other compile failures.

The canonical native playground prepares generated inputs and runtime assets, opens one captured `RunSource`, prepares missing model passes, publishes native runtime and only then builds the host renderer from that same source and records its host/guest identity. The WGPU renderer directly depends on `semio-os-config`; the earlier held `00ca` build reached that crate only within the large renderer closure. A separate earlier managed `cargo check -p semio-os-config` on the same captured source can detect these derive failures but is extra work, may exercise different feature unification and codegen than the renderer, and cannot replace the final host receipt or promise cache reuse. A clean fail-fast change would need an owned, source-bound prerequisite in the existing captured source, preserve serialized/admitted capacity and exact host features/profile, and prove no circular prerequisite before the model or renderer publication order is changed. No such supported automatic fast path was established here.

The repaired native run `20261210T055153346Z-25474-x77kl8` was still waiting for its 2,048 MB capacity request at the sampled tail. No competing build or production edit was started.
