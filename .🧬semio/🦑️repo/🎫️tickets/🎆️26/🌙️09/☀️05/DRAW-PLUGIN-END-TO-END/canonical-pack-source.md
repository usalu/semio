# Canonical pack source admission

The producer reported an unresolved `canonical_pack` module in the DSL schema encoder. Both the live tree and its captured snapshot lacked the declared `🌿️canonical-pack.rs`. Added the missing module, mapping canonical native values to borrowed field projections and rejecting derived forms that cannot be represented without materialization. Inline focused Rust tests cover byte custody and refusal. The existing OS publication adapter has tests comparing Pack output to the Pack runtime.

Focused model-crate tests were submitted through the governed repo test runner; their result remains pending. The separate manifest and lock work is owned by the native generation agent.
