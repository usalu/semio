# Adjacent Norm value-derive audit

The recorded native retry failed on eight `serde(rename_all="camelCase")` versus missing `value(rename_all)` diagnostics, all in compliance `check-results/🦀️.rs`. The live file now has matching value attributes on those eight types. Within the searched Norm compliance and app-surface Rust sources, no additional direct serde rename-all / value-derive mismatch was found. The two serde-only `Identity` and `Target` structs in `child-identity-oracle` do not derive framework values and do not require a value attribute.

The design-case row macro calls pass serde camelCase; the `list_delta!` expansion supplies matching value camelCase attributes, while direct case rows and the compliance row-patch macros also declare matching value settings. This is a source audit, not a compiler pass: conditional features, macro expansion outside this scope, unrelated errors, and actual serialized-value agreement remain unverified. No source was changed or build started.
