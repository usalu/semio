# 🩹 First Errors of `semio-plugin-composition-emission` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:54:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🧪️tests/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🧪️tests/🦀️.rs:16:108
   |
16 | ...d(||cursor.advance(source,RetainedCloneGrant{maximum_items:0,..grant}).unwrap());assert_eq!(step.progress(),Default::default());a...
   |               ------- ^^^^^^ expected `MemberGenesisEnvelopeSource<'_>`, found `MemberGenesisEnvelopeSource<'_, Vec<u8>>`
   |               |
   |               arguments to this method are incorrect
   |
   = note: expected struct `MemberGenesisEnvelopeSource<'_, [u8]>`
              found struct `MemberGenesisEnvelopeSource<'_, Vec<u8>>`
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🦀️.rs:19:12
   |
19 |     pub fn advance(&mut self,source:store::MemberGenesisEnvelopeSource<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,semio...
   |            ^^^^^^^           ---------------------------------------------
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🧪️tests/🦀️.rs:17)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🧪️tests/🦀️.rs:17:125
   |
17 | ...d(||cursor.advance(source,grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(heap.released_bytes,0);assert_eq!(heap...
   |               ------- ^^^^^^ expected `MemberGenesisEnvelopeSource<'_>`, found `MemberGenesisEnvelopeSource<'_, Vec<u8>>`
   |               |
   |               arguments to this method are incorrect
   |
   = note: expected struct `MemberGenesisEnvelopeSource<'_, [u8]>`
              found struct `MemberGenesisEnvelopeSource<'_, Vec<u8>>`
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🦀️.rs:19:12
   |
19 |     pub fn advance(&mut self,source:store::MemberGenesisEnvelopeSource<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,semio...
   |            ^^^^^^^           ---------------------------------------------
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🧪️tests/🦀️.rs:23)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🧪️tests/🦀️.rs:23:123
   |
23 | ...d(||cursor.advance(source,grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(heap.released_bytes,0);assert_eq!(heap...
   |               ------- ^^^^^^ expected `MemberGenesisEnvelopeSource<'_>`, found `MemberGenesisEnvelopeSource<'_, Vec<u8>>`
   |               |
   |               arguments to this method are incorrect
   |
   = note: expected struct `MemberGenesisEnvelopeSource<'_, [u8]>`
              found struct `MemberGenesisEnvelopeSource<'_, Vec<u8>>`
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🦀️.rs:19:12
   |
19 |     pub fn advance(&mut self,source:store::MemberGenesisEnvelopeSource<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,semio...
   |            ^^^^^^^           ---------------------------------------------
```
