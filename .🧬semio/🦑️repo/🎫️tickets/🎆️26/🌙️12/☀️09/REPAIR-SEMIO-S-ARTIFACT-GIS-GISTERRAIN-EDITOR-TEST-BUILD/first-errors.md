# 🩹 First Errors of `semio-s-artifact-gis-gisterrain-editor` (tests)

Workspace `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T06:36:16Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml --jobs 1 -p semio-s-artifact-gis-gisterrain-editor -p semio-s-artifact-gis-gisterrain-operations -p semio-s-artifact-gis-gisterrain-inferences -p semio-s-artifact-gis-gisterrain-schema -p semio-s-artifact-gis-gisterrain-relocated-engine-tests -p semio-s-artifact-gis-gisterrain-terrain-descriptor -p semio-s-artifact-gis-gisterrain`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🧪️tests/🧬️history/🦀️.rs:84)

```text
error[E0624]: associated function `new` is private
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🧪️tests/🧬️history/🦀️.rs:84:43
    |
 84 |     let factory = Gis3dCommandJobFactory::new("s.gis.gisterrain@1/*#editor");
    |                                           ^^^ private associated function
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🦀️.rs:295:5
    |
295 |     fn new(controller_id: &str) -> Self {
    |     ----------------------------------- private associated function defined here
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:96)

```text
error[E0432]: unresolved import `crate::artifact::editor::gis3d::unit_tests`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:96:74
   |
96 |     use crate::artifact::editor::gis3d::{create_gis3d_app, terrain_data, unit_tests::context};
   |                                                                          ^^^^^^^^^^ could not find `unit_tests` in `gis3d`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:105)

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:105:9
    |
105 |     let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    |         ^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
    = note: all local variables must have a statically known size
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:105)

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:105:16
    |
105 |     let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
    = note: all local variables must have a statically known size
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:105)

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:105:83
    |
105 |     let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    |                                                                                   ^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
note: required by an implicit `Sized` bound in `std::task::Poll`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/task/poll.rs:14:15
    |
 14 | pub enum Poll<T> {
    |               ^ required by the implicit `Sized` requirement on this type parameter in `Poll`
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:113)

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:113:9
    |
113 |     let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    |         ^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
    = note: all local variables must have a statically known size
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:113)

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:113:16
    |
113 |     let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
    = note: all local variables must have a statically known size
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:113)

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../🎭️modes/👁️view/🧪️tests/🧩️mounted/🦀️.rs:113:83
    |
113 |     let body = context::render_at(&mut mounted, GIS3D_PLAY_BODY_COMPOSITE, &view).await;
    |                                                                                   ^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
note: required by an implicit `Sized` bound in `std::task::Poll`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/task/poll.rs:14:15
    |
 14 | pub enum Poll<T> {
    |               ^ required by the implicit `Sized` requirement on this type parameter in `Poll`
```
