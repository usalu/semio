# 🩹 First Errors of `semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T03:01:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-bitmap-fill -p semio-s-artifact-wfc-bitmap-pin-solution -p semio-s-artifact-wfc-bitmap-bitmap -p semio-s-artifact-wfc-bitmap-tests -p semio-s-artifact-wfc-bitmap-transient -p semio-s-artifact-wfc-bitmap-inferences -p semio-s-artifact-wfc-bitmap-schema -p semio-s-artifact-wfc-bitmap-snapshot -p semio-s-artifact-wfc-bitmap-mut-family -p semio-s-artifact-wfc-bitmap-mut-family-2 -p semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin -p semio-s-artifact-wfc-bitmap`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️resize-output/🧪️tests/🖼️shrinks/📦️packages/🦀️rust/🪞️mirror/././../../../../../../../../../../../../🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs:405)

```text
error[E0616]: field `stage` of struct `semio_s_artifact_wfc_bitmap_inferences::host::inferences::BitmapInferenceJob` is private
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️resize-output/🧪️tests/🖼️shrinks/📦️packages/🦀️rust/🪞️mirror/././../../../../../../../../../../../../🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs:405:29
    |
405 |             let stage = job.stage;
    |                             ^^^^^ private field
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️resize-output/🧪️tests/🖼️shrinks/📦️packages/🦀️rust/🪞️mirror/././../../../../../../../../../../../../🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs:406)

```text
error[E0624]: method `progress` is private
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️resize-output/🧪️tests/🖼️shrinks/📦️packages/🦀️rust/🪞️mirror/././../../../../../../../../../../../../🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs:406:32
    |
406 |             let progress = job.progress();
    |                                ^^^^^^^^ private method
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./../../../../../../../../🔨️modules/🏠️host/💡️inferences/🦀️.rs:310:5
    |
310 |     pub(crate) fn progress(&self) -> (usize, usize) {
    |     ----------------------------------------------- private method defined here
```
