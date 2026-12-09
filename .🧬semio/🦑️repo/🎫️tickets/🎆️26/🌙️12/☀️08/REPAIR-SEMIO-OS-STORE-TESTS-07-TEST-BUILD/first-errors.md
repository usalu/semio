# 🩹 First Errors of `semio-os-store-tests-07` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:187)

```text
error[E0433]: cannot find `original_close` in `crate`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:187:181
    |
187 | ...wner(){return true}match crate::original_close::close_encode(native,caller_grant()).result{Ok(step)=>if step.progress()==Default...
    |                                    ^^^^^^^^^^^^^^ could not find `original_close` in the crate root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:188)

```text
error[E0433]: cannot find `original_close` in `crate`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:188:172
    |
188 | ..._owner(){return}let step=crate::original_close::close_encode(native,caller_grant()).result.unwrap();assert!(step.progress()!=Def...
    |                                    ^^^^^^^^^^^^^^ could not find `original_close` in the crate root
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:194)

```text
error[E0433]: cannot find `original_close` in `crate`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:194:25
    |
194 |         let step=crate::original_close::close_decode(native,caller_grant()).result.unwrap();
    |                         ^^^^^^^^^^^^^^ could not find `original_close` in the crate root
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:706)

```text
error[E0433]: cannot find `NativeDecodeWorkIssuer` in `native_decoding`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:706:101
    |
706 | ...ned::native_decoding::NativeDecodeWorkIssuer::new();let mut work_loan=issuer.loan(&mut loan);
    |                          ^^^^^^^^^^^^^^^^^^^^^^ could not find `NativeDecodeWorkIssuer` in `native_decoding`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:707)

```text
error[E0433]: cannot find `NativeDecodeWorkIssuer` in `native_decoding`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:707:284
    |
707 | ...ned::native_decoding::NativeDecodeWorkIssuer::new();let mut other_loan=other_issuer.loan(&mut other);assert!(native.with_work_re...
    |                          ^^^^^^^^^^^^^^^^^^^^^^ could not find `NativeDecodeWorkIssuer` in `native_decoding`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:708)

```text
error[E0433]: cannot find `NativeDecodeWorkIssuer` in `native_decoding`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:708:130
    |
708 | ...ned::native_decoding::NativeDecodeWorkIssuer::new();let mut first_loan=first_issuer.loan(&mut first);let mut second=semio_framew...
    |                          ^^^^^^^^^^^^^^^^^^^^^^ could not find `NativeDecodeWorkIssuer` in `native_decoding`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:709)

```text
error[E0433]: cannot find `NativeDecodeWorkIssuer` in `native_decoding`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:709:160
    |
709 | ...ned::native_decoding::NativeDecodeWorkIssuer::new();let mut other_loan=other_issuer.loan(&mut other);assert!(native.with_work_re...
    |                          ^^^^^^^^^^^^^^^^^^^^^^ could not find `NativeDecodeWorkIssuer` in `native_decoding`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/../🛂️validation/🧪️tests/🦀️.rs:33)

```text
error[E0433]: cannot find `original_close` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌲️bin-07/📦️packages/🦀️rust/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/../🛂️validation/🧪️tests/🦀️.rs:33:307
   |
33 | ... canceled",loaned_decode,crate::original_close::close_decode);
   |                                    ^^^^^^^^^^^^^^ could not find `original_close` in the crate root
```
