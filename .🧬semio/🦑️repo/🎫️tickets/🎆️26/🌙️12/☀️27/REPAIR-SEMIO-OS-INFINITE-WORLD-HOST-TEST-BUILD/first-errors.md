# 🩹 First Errors of `semio-os-infinite-world-host` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m20 at 2026-12-27T16:04:24Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-blob-port -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge -p semio-os-infinite-world-host -p semio-os-infinite-world-model -p semio-os-infinite-world-components -p semio-os-infinite-world-scene -p semio-os-infinite-world-cursors -p semio-os-infinite-world-handle-drag`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🧭️selection-owner/🧪️mesh-pages.rs:33)

```text
error[E0432]: unresolved import `super::super::PreviewProgress`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🧭️selection-owner/🧪️mesh-pages.rs:33:9
   |
33 |     use super::super::PreviewProgress;
   |         ^^^^^^^^^^^^^^---------------
   |                       |
   |                       no `PreviewProgress` in `component_preview_selection_owner`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs:781)

```text
error[E0599]: no method named `presentation` found for tuple `(u64, u64)` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs:781:46
    |
781 |             let (label, fraction) = progress.presentation(locale);
    |                                              ^^^^^^^^^^^^ method not found in `(u64, u64)`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs:518)

```text
error[E0599]: no method named `presentation` found for tuple `(u64, u64)` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs:518:46
    |
518 |             let (label, fraction) = progress.presentation(state.session.modelling_locale);
    |                                              ^^^^^^^^^^^^ method not found in `(u64, u64)`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/📥️snapshot-and-input/🦀️.rs:481)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/📥️snapshot-and-input/🦀️.rs:481:9
    |
481 |     if !state.component_preview_selection.retire_step(context)? { return Ok(false); }
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the `?` operator cannot be applied to type `bool`
    |
    = help: the nightly-only, unstable trait `Try` is not implemented for `bool`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧰️testkit/🦀️.rs:26)

```text
error[E0599]: no method named `expect` found for type `bool` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧰️testkit/🦀️.rs:26:107
   |
26 | ...omponent_preview_selection.retire_step(context).expect("funded component retirement")) { break; }
   |                                                    ^^^^^^ method not found in `bool`
```
