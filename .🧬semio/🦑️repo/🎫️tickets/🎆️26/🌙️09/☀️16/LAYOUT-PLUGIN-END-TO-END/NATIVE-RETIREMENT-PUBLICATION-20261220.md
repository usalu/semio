# Native Retirement Publication Ownership

The Layout component build reported E0425 for `NativeRetirementDecodeControl` at Store one-item lifted publication. The type is owned by `semio-framework-value-native-decoding-loan`, whose library source is the native retirement module. Both Store one-item lifted publication and plugin composition publication now reference that owner. The composition publication manifest now directly names the loan package; Store already had the required dependency. The three paged-one-item mutation-apply test qualifications were corrected as well, using their existing loan dependency.

The 179 non-ticket Cargo lockfiles containing plugin composition publication were reconciled to its direct loan dependency. Two did not previously contain the loan package entry; the package's dependencies were already present in each. The corresponding closure update and TOML validation are reproducible with `retirement-all-locks.ts`; `retirement-publication-locks.ts` covers the six initial build-relevant closures.

Validation: Bun parsed all 179 lockfiles after reconciliation. Rustfmt parsed the two changed production modules and the changed test module using edition 2024 and `skip_children=true`. No Rust compilation was launched for this change; the Layout component build is managed separately by the coordinating agent.

## Additional consumer check

The DIN 4108 inference package already declares the loan crate. Its zone recovery module now imports the retirement control from that crate as well. This consumer is outside the Layout component graph. The change needs no additional lock edge.

The managed `wasm32-wasip2` Layout build emitted fresh artifacts for both `semio_os_store_one_item_batch` and `semio_plugin_composition_publication` from snapshot `8d7614f7394b`. The original production type-resolution failure was absent from both compiles. The native test binaries still need execution.
