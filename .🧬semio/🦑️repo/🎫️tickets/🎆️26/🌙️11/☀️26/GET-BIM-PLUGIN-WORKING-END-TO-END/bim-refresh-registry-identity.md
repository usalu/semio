# Disabled surface registry identity

The unselected overlay `🗑️generated/bim-refresh-registry-identity-stage/review.json` has SHA-256 `1ba14c1cb08e45a2a100d4460f3c223f770fa99511f64d228a61d339d78c3434` and layers on the retained-source stage.

A registry starts with a private zero identity. Only the funded, disabled original-refresh completion path can allocate its nonzero process-local identity from a monotonic AtomicU64; checked exhaustion leaves the identity absent, and targets lacking 64-bit atomics always deny issuance. The completion record compares that identity and the registry's version instead of treating its address as durable identity. The token moves with the registry. Ordinary construction does not allocate a token, and ordinary refresh remains gated off.

The identity is local to one instantiated copy of the native module, is not actor or cross-process authority, and is never serialized. It does not itself pin a registry, guarantee every mutation changes version, authorize any caller, or produce a witness. Source and lifecycle custody, full mutation/version auditing, production grant accounting and native execution remain prerequisites.

The source is parsed with tree-sitter; SQLite vectors check distinct registries, unassigned tokens and stale versions. A separate native atomic concurrency/exhaustion fixture is provided, but native compilation could not be admitted because machine capacity was insufficient. Neither fixture executes the complete refresh.
