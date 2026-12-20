# 🩹 First Errors of `semio-s-artifact-wfc-bitmap-snapshot` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m13 at 2026-12-19T07:55:45Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml --jobs 4 -p semio-s-artifact-wfc-bitmap-fill -p semio-s-artifact-wfc-bitmap-pin-solution -p semio-s-artifact-wfc-bitmap-bitmap -p semio-s-artifact-wfc-bitmap-tests -p semio-s-artifact-wfc-bitmap-transient -p semio-s-artifact-wfc-bitmap-inferences -p semio-s-artifact-wfc-bitmap-schema -p semio-s-artifact-wfc-bitmap-snapshot -p semio-s-artifact-wfc-bitmap-mut-family -p semio-s-artifact-wfc-bitmap-mut-family-2 -p semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin -p semio-s-artifact-wfc-bitmap`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🔺️diff/🦀️.rs:5)

```text
error[E0432]: unresolved import `crate::schema::snapshot::BitmapSolver`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🔺️diff/🦀️.rs:5:172
  |
5 | ...el, BitmapSnapshot, BitmapSolver};
  |                        ^^^^^^^^^^^^ no `BitmapSolver` in `mirror::standards::v1::subsets::any::schema::snapshot`
  |
help: a similar name exists in the module
  |
5 - use crate::schema::snapshot::{pin_key, read_region, resized_buffer, BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel, BitmapPinnedPixel, BitmapSnapshot, BitmapSolver};
5 + use crate::schema::snapshot::{pin_key, read_region, resized_buffer, BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel, BitmapPinnedPixel, BitmapSnapshot, BitmapColor};
  |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🧬️mutations/⚙️change-solver/🦀️.rs:6)

```text
error[E0432]: unresolved import `crate::schema::snapshot::BitmapSolver`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🧬️mutations/⚙️change-solver/🦀️.rs:6:47
  |
6 | use crate::schema::snapshot::{BitmapSnapshot, BitmapSolver};
  |                                               ^^^^^^^^^^^^ no `BitmapSolver` in `mirror::standards::v1::subsets::any::schema::snapshot`
  |
  = note: unresolved item `crate::schema::diff::retained::BitmapSolver` exists but is inaccessible
help: a similar name exists in the module
  |
6 - use crate::schema::snapshot::{BitmapSnapshot, BitmapSolver};
6 + use crate::schema::snapshot::{BitmapSnapshot, BitmapColor};
  |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:15)

```text
error[E0432]: unresolved imports `crate::schema::snapshot::BitmapRestart`, `crate::schema::snapshot::BitmapSolver`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:15:118
   |
15 | ...el, BitmapRestart, BitmapSnapshot, BitmapSolver};
   |        ^^^^^^^^^^^^^                  ^^^^^^^^^^^^ no `BitmapSolver` in `mirror::standards::v1::subsets::any::schema::snapshot`
   |        |
   |        no `BitmapRestart` in `mirror::standards::v1::subsets::any::schema::snapshot`
   |
   = note: unresolved item `crate::schema::diff::retained::BitmapSolver` exists but is inaccessible
help: a similar name exists in the module
   |
15 - use crate::schema::snapshot::{BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel, BitmapPinnedPixel, BitmapRestart, BitmapSnapshot, BitmapSolver};
15 + use crate::schema::snapshot::{BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel, BitmapPinnedPixel, BitmapRestart, BitmapSnapshot, BitmapColor};
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:3)

```text
error[E0432]: unresolved imports `crate::standards::v1::subsets::any::schema::snapshot::BitmapSolver`, `crate::standards::v1::subsets::any::schema::snapshot::BitmapRestart`, `crate::standards::v1::subsets::any::schema::snapshot::BITMAP_HEURISTICS`, `crate::standards::v1::subsets::any::schema::snapshot::BITMAP_RESTART_KINDS`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:3:157
  |
3 | ...pColor,BitmapPinnedPixel,BitmapSolver,BitmapRestart,BITMAP_HEURISTICS,BITMAP_RESTART_KINDS};
  |                             ^^^^^^^^^^^^ ^^^^^^^^^^^^^ ^^^^^^^^^^^^^^^^^ ^^^^^^^^^^^^^^^^^^^^ no `BITMAP_RESTART_KINDS` in `mirror::standards::v1::subsets::any::schema::snapshot`
  |                             |            |             |
  |                             |            |             no `BITMAP_HEURISTICS` in `mirror::standards::v1::subsets::any::schema::snapshot`
  |                             |            no `BitmapRestart` in `mirror::standards::v1::subsets::any::schema::snapshot`
  |                             no `BitmapSolver` in `mirror::standards::v1::subsets::any::schema::snapshot`
  |
  = note: unresolved item `crate::schema::diff::retained::BitmapSolver` exists but is inaccessible
  = note: unresolved item `crate::standards::v1::subsets::any::io::text::snapshot::mutations_codec::BitmapRestart` exists but is inaccessible
help: a similar name exists in the module
  |
3 - use crate::standards::v1::subsets::any::schema::snapshot::{BitmapSnapshot,BitmapInput,BitmapOutputSpec,BitmapOverlappingModel,BitmapColor,BitmapPinnedPixel,BitmapSolver,BitmapRestart,BITMAP_HEURISTICS,BITMAP_RESTART_KINDS};
3 + use crate::standards::v1::subsets::any::schema::snapshot::{BitmapSnapshot,BitmapInput,BitmapOutputSpec,BitmapOverlappingModel,BitmapColor,BitmapPinnedPixel,BitmapColor,BitmapRestart,BITMAP_HEURISTICS,BITMAP_RESTART_KINDS};
  |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:171)

```text
error[E0425]: cannot find value `BITMAP_HEURISTICS` in module `crate::schema::snapshot`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:171:34
    |
171 |     if !crate::schema::snapshot::BITMAP_HEURISTICS.contains(&solver.heuristic.as_str()) || !crate::schema::snapshot::BITMAP_RESTART...
    |                                  ^^^^^^^^^^^^^^^^^ not found in `crate::schema::snapshot`
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:171)

```text
error[E0425]: cannot find value `BITMAP_RESTART_KINDS` in module `crate::schema::snapshot`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:171:118
    |
171 | ...r()) || !crate::schema::snapshot::BITMAP_RESTART_KINDS.contains(&solver.restart.kind.as_str()) {
    |                                      ^^^^^^^^^^^^^^^^^^^^ not found in `crate::schema::snapshot`
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🔺️diff/🧳️retained.rs:206)

```text
error[E0599]: no method named `progress` found for type `!` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🔺️diff/🧳️retained.rs:206:40
    |
206 |                     p = Self::add(step.progress());
    |                                        ^^^^^^^^ method not found in `!`
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🔺️diff/🧳️retained.rs:210)

```text
error[E0609]: no field `solver` on type `&mut subsets::any::schema::snapshot::component::BitmapSnapshot`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🔺️diff/🧳️retained.rs:210:82
    |
210 |                         *self.old_solver = Some(std::mem::replace(&mut candidate.solver, value));
    |                                                                                  ^^^^^^ unknown field
    |
    = note: available fields are: `schema`, `seed`, `input`, `output`, `model`, `pinned`
```
