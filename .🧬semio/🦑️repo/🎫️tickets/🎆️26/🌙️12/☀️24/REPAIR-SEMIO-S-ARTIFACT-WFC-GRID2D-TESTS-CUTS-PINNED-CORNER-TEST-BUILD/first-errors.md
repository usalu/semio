# 🩹 First Errors of `semio-s-artifact-wfc-grid2d-tests-cuts-pinned-corner` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T15:39:58Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml --jobs 4 -p semio-s-artifact-wfc-grid2d-v1 -p semio-s-artifact-wfc-grid2d-inferences -p semio-s-artifact-wfc-grid2d-schema -p semio-s-artifact-wfc-grid2d-snapshot -p semio-s-artifact-wfc-grid2d-diff -p semio-s-artifact-wfc-grid2d-create-tile -p semio-s-artifact-wfc-grid2d-tests-cuts-pinned-corner -p semio-s-artifact-wfc-grid2d-rule-mutations -p semio-s-artifact-wfc-grid2d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:48)

```text
error[E0432]: unresolved import `semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:48:41
   |
48 | ... pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----
   |                                                                                                                  |
   |                                                                                                                  no `json` in `mirror::standards::v1::subsets::any::io::import::deserializers::artifacts`
   |
help: consider importing one of these modules instead
   |
48 -                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
48 +                                 pub use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json;
   |
48 -                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
48 +                                 pub use semio_s_artifact_wfc_grid2d_create_tile::standards::v1::subsets::any::io::export::serializers::artifacts::json;
   |
48 -                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
48 +                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::export::serializers::artifacts::json;
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:48)

```text
error[E0432]: unresolved import `semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:48:41
   |
48 | ... pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----
   |                                                                                                                  |
   |                                                                                                                  no `json` in `mirror::standards::v1::subsets::any::io::import::deserializers::artifacts`
   |
help: consider importing one of these modules instead
   |
48 -                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
48 +                                 pub use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json;
   |
48 -                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
48 +                                 pub use semio_s_artifact_wfc_grid2d_create_tile::standards::v1::subsets::any::io::export::serializers::artifacts::json;
   |
48 -                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
48 +                                 pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::io::export::serializers::artifacts::json;
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:19)

```text
error[E0433]: cannot find module or crate `png` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:19:23
   |
19 |     let mut encoder = png::Encoder::new(&mut bytes, decoded.width, decoded.height);
   |                       ^^^ use of unresolved module or unlinked crate `png`
   |
   = help: if you wanted to use a crate named `png`, use `cargo add png` to add it to your `Cargo.toml`
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:21)

```text
error[E0433]: cannot find module or crate `png` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:21:23
   |
21 |     encoder.set_depth(png::BitDepth::Eight);
   |                       ^^^ use of unresolved module or unlinked crate `png`
   |
   = help: if you wanted to use a crate named `png`, use `cargo add png` to add it to your `Cargo.toml`
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:23)

```text
error[E0433]: cannot find module or crate `png` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:23:22
   |
23 |     let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
   |                      ^^^ use of unresolved module or unlinked crate `png`
   |
   = help: if you wanted to use a crate named `png`, use `cargo add png` to add it to your `Cargo.toml`
help: there is an enum variant `semio_framework::MeshCanonicalIntakeSource::Decoder` and 1 other; try using the variant's enum
   |
23 -     let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
23 +     let mut reader = semio_framework::MeshCanonicalIntakeSource::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
   |
23 -     let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
23 +     let mut reader = semio_plugin::MeshCanonicalIntakeSource::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
   |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:20)

```text
error[E0433]: cannot find module or crate `png` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../../🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs:20:23
   |
20 |     encoder.set_color(png::ColorType::Rgba);
   |                       ^^^ use of unresolved module or unlinked crate `png`
   |
   = help: if you wanted to use a crate named `png`, use `cargo add png` to add it to your `Cargo.toml`
help: consider importing this enum
   |
 1 + use image::ColorType;
   |
help: if you import `ColorType`, refer to it directly
   |
20 -     encoder.set_color(png::ColorType::Rgba);
20 +     encoder.set_color(ColorType::Rgba);
   |
```
