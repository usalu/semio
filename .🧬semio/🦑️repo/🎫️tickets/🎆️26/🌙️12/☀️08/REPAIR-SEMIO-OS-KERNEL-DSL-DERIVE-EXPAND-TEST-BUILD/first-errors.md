# 🩹 First Errors of `semio-os-kernel-dsl-derive-expand` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:19:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive -p semio-os-kernel-dsl-derive-expand -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧩️expand/📦️packages/🦀️rust/../../../🔁️mutations-expansion/../🧳️retained/🦀️.rs:144)

```text
error[E0382]: borrow of moved value: `variants`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧩️expand/📦️packages/🦀️rust/../../../🔁️mutations-expansion/../🧳️retained/🦀️.rs:144:70
    |
133 |   let variants=fixture["variants"].as_array().unwrap().iter().map(|v|v.as_str().unwrap()).collect::<Vec<_>>();
    |       -------- move occurs because `variants` has type `Vec<&str>`, which does not implement the `Copy` trait
...
142 |   for variant in variants{assert!(source.contains(variant));}
    |                  -------- `variants` moved due to this implicit call to `.into_iter()`
143 |   assert!(source.contains("decide_reply"));assert!(source.contains("close_reply"));assert!(source.contains("retained_conclude"));as...
144 |   assert_eq!(source.matches("reply . progress () , recover").count(),variants.len(),"each child close remains parent progress until...
    |                                                                      ^^^^^^^^ value borrowed here after move
    |
note: `into_iter` takes ownership of the receiver `self`, which moves `variants`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/iter/traits/collect.rs:312:18
    |
312 |     fn into_iter(self) -> Self::IntoIter;
    |                  ^^^^
help: consider iterating over a slice of the `Vec<&str>`'s content to avoid moving into the `for` loop
    |
142 |   for variant in &variants{assert!(source.contains(variant));}
    |                  +
```
