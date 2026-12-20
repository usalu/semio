# Retirement Loan Consumers

The Wasm build failed with E0425 at `semio-os-store-one-item-batch`'s `recover_preparation_native`: the retirement control moved out of the native-decoding crate. The exact stale qualification was replaced with `semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl` in:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🧪️tests/🦀️.rs`

Batch already declared the loan dependency. Added the direct loan path to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/📦️packages/🦀️rust/Cargo.toml` and updated its dependency row in 176 tracked non-ticket workspace locks, including Hub and XLSX. None lacked the loan package; a subsequent read found exactly one new row in each. See `composition-loan-locks.md` for the full list.

A repository-wide exact search found no remaining `semio_framework_value_native_decoding::NativeRetirementDecodeControl` references. The coordinator independently repaired the same removed re-export in two DIN inference modules and reports a successful repo rustfmt parse. The admitted component rerun is active; no compilation or test verdict is claimed for this repair yet.
