# DWG opaque SQLite TypeScript

The TypeScript entity projection now uses the existing document table for opaque entities and reconstructs that row before relational common reads. The exact JSON syntax decoder rejects duplicate members; domain validation checks required and unknown members, integer bounds, byte arrays and graphic presence. Unsigned 64-bit lexemes and negative zero retain exact values. Undefined object fields are omitted deterministically; the bounded encoder checks cancellation, yields and reports progress. Nonfinite document floats are refused because the native JSON encoding cannot preserve them.

The shared neutral fixture and support export cover absent, empty and nonempty graphics, maximum handles, negative zero and nonfinite scale refusal. Focused independent SQLite tests passed 4 tests and 36 assertions in `20261228T025452280Z-86129-rgyaax`; they include duplicate and unknown members, explicit null graphic, bounded encoding and cancellation. The native cross-language round trip and scoped TypeScript typecheck remain pending. The typecheck `20261228T025229063Z-78989-iurii1` is queued behind other work.

After shared-fixture and bounded encoder integration, focused tests passed 4 tests and 42 assertions in `20261228T025534884Z-88236-1y9irb`, including invalid byte and out-of-range u64. The encoder emits sorted keys and omits undefined fields. Both +infinity and a NaN payload are refused explicitly.

The scoped TypeScript typecheck was canceled after 316 seconds waiting for shared capacity; it never ran. Rust cross-language verification is owned separately.
