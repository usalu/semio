# Native decode and store interface preflight

The six scoped live source files (value native-owned root and protocol, pack value decode receiving, OS store native snapshot receiving and IO, and OS list-delta) match corrected immutable source cut e353c4b5c982 byte for byte (20261220T152758953Z-20069-cv4vs0). They also match prior cut 2b80427eb1ab. The native-owned facade reexports NativeDecodeControl from the native-decoding owner and NativeRetirementDecodeControl from the native-decoding-loan owner; the protocol uses the current opaque NativeRecoveryLoan::value constructor and finish_recovery. Store snapshot receiving uses the reexported retirement control and direct close-control owner. List-delta controlled FromValue calls match the provider methods and the facade native decode control route. No definite interface mismatch was established in this limited inspection.

The earlier emitter output 20261220T150109116Z-78485-8sbb7d already recorded successful compiler artifacts for native decoding, native decoding loan and native owned with these same source bytes; it had no reported compiler errors at inspection. That is evidence for those artifacts on that run, not proof of the pack, OS store or list-delta crates, or of the corrected run as a whole. No compile, source edit or snapshot mutation was performed for this preflight.


## Store IO missing loan crate

Canonical run 20261220T153009945Z-23033-1hi3um failed E0433 at Store IO line 48: it named semio_framework_value_native_decoding_loan directly without declaring that dependency. The crate already depends on semio-framework-value, which reexports native-owned native_decoding, which in turn reexports the exact loan type; the native snapshot receiver uses the same native-owned module. Restored that canonical facade path in the trait (also matching verified g1-m04 peer) without changing manifests or locks.

Rust parser-only run 20261220T160916102Z-74567-qcxmix passed; independent @iarna/toml parsing and source owner-chain check passed 20261220T160916098Z-74566-zqbwxs. These checks do not type-check the crate; a fresh native source cut and compilation remain necessary.
