# Retained transition row comparison

`RetainedTransitionRowComparison` is exposed through `semio_os_spr::causal` via the existing replication facade. It owns fixed scalar cursor state, compares both original row addresses on each turn, and compares every envelope field in bounded text chunks or funded paged-byte reads. Its result represents row equality only; the caller must keep both originals immutable and revalidate their source and Store authority on every turn. Address checks do not prove an in-place value was unchanged.

The 22-case language-neutral fixture covers equal rows and changes to identifiers, ordered dependencies and targets, both schema/payload pairs, all timestamp components, transaction identity/tool/presence, and optional metadata. `transition-row-oracle.mjs` validated the fixture expectations with Zod and independent structural equality. The Rust test additionally compares each result against a serde_json value oracle, checks changed row addresses, and exercises denied grants and bounded work. It has not been compiled or run; the fixture-only oracle does not validate the Rust implementation.

Direct source-limit measurement after placement: replication facade production 47,607 bytes and test 79,737 bytes, both below the 262,144-byte cap. The separate pre-existing causal crate test closure is 277,927 bytes, above its cap; its production closure is 211,725 bytes. No native compiler was started.

- Comparator SHA-256: `292ad481ab75e22beaba847bc6dc7ce4718f51c04f9cad829787aa6529205abf`
- Rust test SHA-256: `f6ff639f3b91f8fa59a722fde88dbcf217bbbe2e72d75d4aa3b4ced1f0686a25`
- Neutral fixture SHA-256: `40e88e05e7ab88e166f5f58ae7e50fa14984cffe9265bafacaa4ddf9c908e5f7`
- Replication facade SHA-256: `77d6ee9c845f27afb41e26336df68c1f5acd99ebd1ecbc43110144ad2bf9e7a4`
- SPR root SHA-256: `86097be91f9e2ff8d024b09e937a35529c48f9ca763a9ebb9ddde6b08aec481a`
