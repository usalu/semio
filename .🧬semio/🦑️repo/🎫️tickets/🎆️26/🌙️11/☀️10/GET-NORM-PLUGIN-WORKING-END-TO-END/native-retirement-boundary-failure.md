# Native retirement package boundary failure

The first inference build in exact-cargo-laws-4pXbiP/00 failed before tests. The package semio-framework-value-native-decoding-retirement points its lib target at decode/retirement/🦀️.rs as a crate root, but that source refers to super::NativeDecodeControl, the parent recipient, and decoder crate-level types. Rust reported E0433, E0432 and cascading missing type errors. The manifest also declares a dependency on native-decoding, so the real fix requires reconciling source ownership and visibility rather than changing the first import in isolation.

No source was modified and no additional build was launched.

The active job-context-step manifest had the only direct live framework dependency on the orphan. Its production code already uses the owning native-decoding crate. The receiving integration test also named the orphan without declaring it and now imports the same control through the existing native-owned reexport. Native decoding mounts retirement as its child and publicly reexports that control. The stale edge and orphan lock row were removed from the root, DIN, Hub and framework lockfiles after verifying the exact referencing rows. Layout bridge has many additional stale references absent from live manifests and requires authoritative lock resolution; it was not manually rewritten. These are source and lock inspections, not a Cargo validation.

## Reintroduced edge in QVcfLV

The active job-context-step manifest had again gained the orphan dependency; the receiving test continued to import the canonical native-owned decoder reexport. The dependency was removed again and the exact sole edge and orphan row reconciled in DIN, Hub and framework locks; the root lock was already clear. No build was launched.

The retirement implementation is one physical child explicitly included by native decoding and publicly reexported there. The standalone orphan manifest directly names that child as a crate root, but no current root workspace member or production consumer selects it after the active edge removal. Relocating the child would not prevent a peer from restoring that dependency and would instead leave the revived package with a missing source. Removing or moving the orphan also would not prevent a stale manifest from being reintroduced; source stabilization or issuer-held captures address the replica conflict without introducing a duplicate module.
