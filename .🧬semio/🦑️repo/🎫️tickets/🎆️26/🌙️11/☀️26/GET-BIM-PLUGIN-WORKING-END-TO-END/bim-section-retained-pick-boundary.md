# Section retained pick boundary

Review SHA-256: 65c6059d7b5723431a94adeb6ced1310609169d410681469969cd0523617dbeb. Objects are in `🗑️generated/section-outline-objects`; the review extends the existing Section adapter and retains its other objects.

The typed key holds the complete model and drawing revisions, view and canonical visibility: sorted, deduplicated hidden and isolated sets; first-entry-wins option and workset maps; and optional admission identity. The key constructor reads the actual Section configuration. Current Section gesture picking uses hidden/isolate and Section options/worksets but does not apply its sight/admission predicate, so the exact current predicate corresponds to no admission identity.

A requested key yields one generation lease. Same-key requests do not start a duplicate; stale and duplicate completions, including A → B → A, are returned to their caller. Invalidation and clear return the old Arc for deferred retirement. RetainedSectionPicks supplies one slot per window and permits the future owner to remove one slot at a time. Both paths must use the same owner slot and the caller must retire returned picks outside the active turn.

The Rust unit candidate consumes neutral key and visibility fixtures. The independent SQLite oracle passed five key and five visibility cases. Tree-sitter parsed both Rust postimages without syntax errors. Rust compilation and tests have not run.

This remains an unmounted seam. The current GestureOwner lifecycle synchronously clears caches and reports no retirement demand; placing live SectionPick Arcs in it before funded retirement would introduce unbounded close or invalidation work. Incremental geometry construction, shared-owner lifecycle funding, actual pointer/render wiring, and Section scene publication remain outstanding.
