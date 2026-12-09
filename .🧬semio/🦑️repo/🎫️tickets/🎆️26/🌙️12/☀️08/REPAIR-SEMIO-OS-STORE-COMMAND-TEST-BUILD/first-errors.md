# 🩹 First Errors of `semio-os-store-command` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T19:16:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:33)

```text
error[E0405]: cannot find trait `NativeDecodeWorkRecipient` in module `semio_framework_value_native_owned::native_decoding`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:33:59
   |
33 | ...:native_decoding::NativeDecodeWorkRecipient for EnabledWork<'_>{fn available_work(&mut self,observed:u64)->Result<u64,ValueError>...
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_value_native_owned::native_decoding`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:35)

```text
error[E0405]: cannot find trait `NativeDecodeWorkRecipient` in module `semio_framework_value_native_owned::native_decoding`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:35:59
   |
35 | ...:native_decoding::NativeDecodeWorkRecipient for FiniteWork{fn available_work(&mut self,observed:u64)->Result<u64,ValueError>{1_00...
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_value_native_owned::native_decoding`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:64)

```text
error[E0405]: cannot find trait `NativeDecodeWorkRecipient` in module `semio_framework_value_native_owned::native_decoding`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:64:72
   |
64 | ...:native_decoding::NativeDecodeWorkRecipient for Work{fn available_work(&mut self,observed:u64)->Result<u64,ValueError>{let limit:...
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_value_native_owned::native_decoding`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:64)

```text
error[E0405]: cannot find trait `NativeDecodeConstructionRecipient` in module `semio_framework_value_native_owned::native_decoding`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:64:581
   |
64 | ..._framework_value_native_owned::native_decoding::NativeDecodeConstructionRecipient for Physical{fn submitted(&self)->semio_framewo...
   |                                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🦀️.rs:73:1
   |
73 | pub trait OriginalConstructionRecipient:Send{
   | -------------------------------------------- similarly named trait `OriginalConstructionRecipient` defined here
   |
help: a trait with a similar name exists
   |
64 -  struct Work;impl semio_framework_value_native_owned::native_decoding::NativeDecodeWorkRecipient for Work{fn available_work(&mut self,observed:u64)->Result<u64,ValueError>{let limit:u64=1;limit.checked_sub(observed).ok_or_else(||ValueError::invariant("native observed work exceeds its actual finite scope"))}fn admits(&mut self,observed:u64,additional:u64)->Result<bool,ValueError>{Ok(observed.checked_add(additional).is_some_and(|n|n<=1))}}#[derive(Default)] struct Physical(semio_framework_value::RetainedCloneProgress);impl semio_framework_value_native_owned::native_decoding::NativeDecodeConstructionRecipient for Physical{fn submitted(&self)->semio_framework_value::RetainedCloneProgress{self.0}fn grant(&mut self,_:semio_framework_value::RetirementDemand)->Result<RetainedCloneGrant,ValueError>{panic!("the real same-wallet grant is already held")}fn accept(&mut self,g:RetainedCloneGrant,p:RetainedCloneProgress)->Result<(),ValueError>{self.0=self.0.checked_add(p)?;assert!(p.fits(g));Ok(())}}
64 +  struct Work;impl semio_framework_value_native_owned::native_decoding::NativeDecodeWorkRecipient for Work{fn available_work(&mut self,observed:u64)->Result<u64,ValueError>{let limit:u64=1;limit.checked_sub(observed).ok_or_else(||ValueError::invariant("native observed work exceeds its actual finite scope"))}fn admits(&mut self,observed:u64,additional:u64)->Result<bool,ValueError>{Ok(observed.checked_add(additional).is_some_and(|n|n<=1))}}#[derive(Default)] struct Physical(semio_framework_value::RetainedCloneProgress);impl semio_framework_value_native_owned::native_decoding::OriginalConstructionRecipient for Physical{fn submitted(&self)->semio_framework_value::RetainedCloneProgress{self.0}fn grant(&mut self,_:semio_framework_value::RetirementDemand)->Result<RetainedCloneGrant,ValueError>{panic!("the real same-wallet grant is already held")}fn accept(&mut self,g:RetainedCloneGrant,p:RetainedCloneProgress)->Result<(),ValueError>{self.0=self.0.checked_add(p)?;assert!(p.fits(g));Ok(())}}
   |
```
