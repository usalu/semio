# Kernel decimal original receiving

The live BackboneEffectOrigin custom codecs require a native_receive_with factory: NativeReceive rejects custom deserializers without an explicit original receiving port. Both fields now use a bounded scalar receiver for the existing canonical u64 decimal-string parser, mapped to their existing u64 type. Native and Serde paths share validation, including zero, leading-zero rejection and overflow. A focused unit test compares native scalar results against serde_json for valid and invalid boundaries.

The coordinator confirmed BackboneEffectOrigin is absent from the pinned fab112 baseline; this change affects the live tree. A targeted prototype kernel check was initiated but cancelled before compilation when the registry reported 466 missing crates; the pinned release build is active and must not be duplicated. The added regression and compile fix remain unverified by execution.
