# Selected Hub lock delta

The existing closed-workspace manifest and lock generator was used on the five selected Norm Hub component roots, with all dependency kinds in its manifest closure. A private temporary materialization under the ticket ran `cargo metadata --format-version=1 --offline` against the mounted Cargo home under `repo capacity run --memory=768 --cpu=1`, with compiler wrappers disabled and `RUSTC=rustc`. The callback captured the candidate and deliberately aborted before the materializer's publication step; its temporary linked view was deleted. No live lock was modified and no reusable mirror was published. Run `20261227T035821460Z-16342-pe6lnj` completed successfully.

The full list of selected seeded-versus-written package identities and resolved dependency edges is `🗑️generated/lock-audit/selected-lock-delta.json`; the reproducible input script is `🗑️generated/lock-audit/selected.ts`. The source Hub lock was unchanged across this operation, SHA-256 `79875c8b89297831185b98dff5dcce352f3d399f5b090a76e085df6ae12cfa18`. The closure contained 2,287 local crates. The pruned seed had 2,689 package identities, and settled metadata had 2,023: 666 identities and 5,927 edges were dropped by narrowing. There were no added identities and exactly two added edges:

- `semio-framework-3d 0.1.0 → semio-framework-3d-inertia 0.1.0`.
- `semio-plugin-runtime-ops 0.1.0 → semio-framework-job-receiving 0.1.0`.

Identity comparison includes package name, version, source, and checksum; references are resolved to identities before edge comparison. The count of dropped edges includes those incident to removed package identities and is not a request to delete those edges from the full Hub lock. This was metadata resolution only, not a Rust compile or an attestation that unrelated source files stayed unchanged.
