# Framing bounds specialization

Open now uses a bounds-only scene traversal. Full assembly and framing share traversal, primitive eligibility, local bounds, and the instance limit. The parity law compares all explicit and fallback scenes, duplicate/cyclic node visitation, and the existing three.js assembly fixture's independent bounds oracle.

The reader's compressed budget is the aggregate of document declarations, cached in its context, not a budget spent by validation. Skipping validation therefore does not change admission; it only avoids warming decompression caches and producing findings.

Bounds-only traversal keeps no list of visited node IDs for the rig and caches only drawable status and local bounds. It builds a parent map only when the document needs implicit roots because it has no scenes. The renderer still gets the same ordered node list and render records through the shared traversal.

Three Rust source files parsed, and the final traversal refinement parsed separately. The independent glTF Transform check against the existing assembly fixture matched the three.js expected bounds within tolerance on both corners. `framing-bounds-oracle.ts` loads the same fixture with the installed glTF Transform reader and applies the glTF-to-scene axis conversion. The advisory source closure stayed within the WASI limits for both crates. Native Rust parity, actual build admission, and the startup speed change remain unmeasured.
