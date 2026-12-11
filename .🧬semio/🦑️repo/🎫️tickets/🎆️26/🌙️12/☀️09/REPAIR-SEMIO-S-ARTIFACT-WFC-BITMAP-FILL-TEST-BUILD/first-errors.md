# 🩹 First Errors of `semio-s-artifact-wfc-bitmap-fill` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T03:01:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-bitmap-fill -p semio-s-artifact-wfc-bitmap-pin-solution -p semio-s-artifact-wfc-bitmap-bitmap -p semio-s-artifact-wfc-bitmap-tests -p semio-s-artifact-wfc-bitmap-transient -p semio-s-artifact-wfc-bitmap-inferences -p semio-s-artifact-wfc-bitmap-schema -p semio-s-artifact-wfc-bitmap-snapshot -p semio-s-artifact-wfc-bitmap-mut-family -p semio-s-artifact-wfc-bitmap-mut-family-2 -p semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin -p semio-s-artifact-wfc-bitmap`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:3)

```text
error[E0463]: can't find crate for `semio_os_kernel`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:3:1
  |
3 | extern crate semio_os_kernel as protocol;
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can't find crate
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:4)

```text
error[E0463]: can't find crate for `semio_os_kernel`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:4:1
  |
4 | extern crate semio_os_kernel as vcs;
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can't find crate
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:3)

```text
error[E0463]: can't find crate for `semio_os_kernel`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:3:1
  |
3 | extern crate semio_os_kernel as protocol;
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can't find crate
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:4)

```text
error[E0463]: can't find crate for `semio_os_kernel`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust/🦀️.rs:4:1
  |
4 | extern crate semio_os_kernel as vcs;
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can't find crate
```
