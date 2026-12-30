# 🩹 First Errors of `semio-framework-value-snapshot-read` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-paged-text -p semio-framework-value -p semio-framework-value-paged -p semio-framework-value-sort -p semio-framework-value-snapshot-read -p semio-framework-value-snapshot-read-registry -p semio-framework-value-snapshot-projection -p semio-framework-value-read -p semio-framework-value-source-hold -p semio-framework-value-native-ordered-engine -p semio-framework-value-ordered -p semio-framework-value-native-encoding -p semio-framework-value-native-encoding-action-tests -p semio-framework-value-native-encoding-tests -p semio-framework-value-native-decoding-retirement -p semio-framework-value-native-decoding-loan -p semio-framework-value-native-receiving-frame -p semio-framework-value-native-shared-slots -p semio-framework-value-native-shared-field -p semio-framework-value-native-decode-handoff -p semio-framework-value-native-decoding -p semio-framework-value-native-outcome -p semio-framework-value-native-number -p semio-framework-value-native-decoding-tests`

## Error 1 (🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:134)

```text
error[E0624]: method `release_page` is private
   --> 🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:134:44
    |
134 |                 "released" => { held.slots.release_page(); },
    |                                            ^^^^^^^^^^^^ private method
    |
   ::: 🔨️modules/🌱️value/📸️snapshot/🔒️registry/📦️packages/🦀️rust/../../🦀️.rs:97:5
    |
 97 |     fn release_page(&mut self) -> usize { self.pages.iter_mut().rev().find(|page| page.is_some()).and_then(Option::take).map_or(0, ...
    |     ----------------------------------- private method defined here
```

## Error 2 (🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:151)

```text
error[E0616]: field `authority_sequence` of struct `semio_framework_value_snapshot_read_registry::SnapshotReadLeaseRegistry` is private
   --> 🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:151:18
    |
151 |         registry.authority_sequence.store(sequence, std::sync::atomic::Ordering::Release);
    |                  ^^^^^^^^^^^^^^^^^^ private field
```

## Error 3 (🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:155)

```text
error[E0616]: field `authority_sequence` of struct `semio_framework_value_snapshot_read_registry::SnapshotReadLeaseRegistry` is private
   --> 🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:155:29
    |
155 |         assert_eq!(registry.authority_sequence.load(std::sync::atomic::Ordering::Acquire), sequence);
    |                             ^^^^^^^^^^^^^^^^^^ private field
```

## Error 4 (🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:156)

```text
error[E0616]: field `authority_sequence` of struct `semio_framework_value_snapshot_read_registry::SnapshotReadLeaseRegistry` is private
   --> 🔨️modules/🌱️value/📸️snapshot/👁️read/📦️packages/🦀️rust/../../🧪️tests/🔒️registry-lock/🦀️.rs:156:39
    |
156 | ...   if state == "busy" { registry.authority_sequence.store(0, std::sync::atomic::Ordering::Release); assert!(registry.try_publish...
    |                                     ^^^^^^^^^^^^^^^^^^ private field
```
