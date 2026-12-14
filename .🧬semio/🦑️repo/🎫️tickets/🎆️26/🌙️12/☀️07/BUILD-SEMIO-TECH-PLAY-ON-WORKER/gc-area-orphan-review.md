# Scoped GC Orphan Review

The soft Warden collection selected `unit-cache`, `cargo-store`, and `source-snapshots`. Ledger mappings associate the first two with the Rust image and the last with the host snapshot tree. Scoped GC already skips host-wide CAS, deduplication, and machine bounds, but the image postpass previously invoked both global orphan sweeps regardless of area. The orphan state-root sweep can detach images and retire a whole state root after its ownership, consumer, holder, and age checks. This establishes a scope violation but does not establish the cause of the earlier missing images.

The collector now runs both orphan sweeps only for unscoped GC, retaining the existing unscoped and selected-image behavior. Existing running processes retain their captured implementation. Focused managed Bun run `20261213T094303001Z-87296-p67bd9` passed one test with three assertions; the test uses SQLite as an oracle for the exact three-area request, a different selected area, and unscoped collection.

No isolated red run was executed before the production edit; the regression was added first and then passed against the fixed source.
