# 🩹 First Errors of `semio-os-history-record-decode-tests` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:59:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink -p semio-renderer-wgpu-shell-tests-chrome-3 -p semio-renderer-wgpu-shell-tests-windows-2 -p semio-renderer-wgpu-shell-tests-chrome-1 -p semio-renderer-wgpu-shell-tests-chrome-2 -p semio-renderer-wgpu-browser-worker`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../📋️records/📦️paged/🧪️tests/🦀️.rs:6)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../📋️records/📦️paged/🧪️tests/🦀️.rs:6:122
  |
6 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
6 - use semio_framework_value_native_owned::{native_decoding::NativeDecodeControl, native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
6 + use semio_framework_value_native_owned::{native_decoding::NativeDecodeControl, native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient};
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../.././../../🔀️origin/🔣️json/🧪️tests/🦀️.rs:11)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../.././../../🔀️origin/🔣️json/🧪️tests/🦀️.rs:11:134
   |
11 | ...ocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeProgress};
   |                    ^^^^^^^^^^^^^^^^^--------------------------
   |                                     |
   |                                     no `NativeDecodeAllocationPort` in `native_decoding`
   |
help: a similar name exists in the module
   |
11 - use semio_framework_value_native_owned::{native_decoding::NativeDecodeRetirementRecipient, native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeProgress};
11 + use semio_framework_value_native_owned::{native_decoding::NativeDecodeRetirementRecipient, native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeProgress};
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🧾️metadata/🧪️tests/🦀️.rs:3)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🧾️metadata/🧪️tests/🦀️.rs:3:84
  |
3 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient, native_decoding::N...
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
3 - use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient, native_decoding::NativeForwardedDecodeControl};
3 + use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient, native_decoding::NativeForwardedDecodeControl};
  |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🔀️transition/🧪️tests/🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🔀️transition/🧪️tests/🦀️.rs:5:84
  |
5 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
5 - use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
5 + use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient};
  |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🧵️edit/🧪️tests/🦀️.rs:4)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🧵️edit/🧪️tests/🦀️.rs:4:84
  |
4 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
4 - use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
4 + use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient};
  |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../📇️identity-records/🧪️tests/🦀️.rs:4)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../📇️identity-records/🧪️tests/🦀️.rs:4:84
  |
4 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
4 - use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
4 + use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient};
  |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../⚔️conflict/🧪️tests/🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../⚔️conflict/🧪️tests/🦀️.rs:5:84
  |
5 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
5 - use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
5 + use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient};
  |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🔀️transition/🛂️payload/🧪️tests/🦀️.rs:3)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPort`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../../🔀️transition/🛂️payload/🧪️tests/🦀️.rs:3:84
  |
3 | ...locationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
  |                     ^^^^^^^^^^^^^^^^^--------------------------
  |                                      |
  |                                      no `NativeDecodeAllocationPort` in `native_decoding`
  |
help: a similar name exists in the module
  |
3 - use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPort, native_decoding::NativeDecodeRetirementRecipient};
3 + use semio_framework_value_native_owned::{native_decoding::NativeAllocationRequest, native_decoding::NativeDecodeAllocationPhase, native_decoding::NativeDecodeRetirementRecipient};
  |
```
