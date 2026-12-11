# ISO 16757 Type 5 Execution Findings

No persistent Type 5 authoring implementation was added in this pass. A field restricted to one representation would be lost in another: `Product` is written explicitly by both SQLite implementations, and the snapshot has separate JSON Schema, GraphQL, protobuf, Rust and TypeScript facets. SQLite readers validate fixed table widths and TypeScript explicitly validates field lists. All must change together, including fixtures and round-trip tests.

The existing product delta is more capable than the earlier audit implies: `Iso16757ProductsRows` is a keyed list delta with a sparse `Iso16757ProductsPatch`, but that patch currently only contains the preferred name. A Type 5-specific patch and inverse can therefore preserve unrelated product fields; adding only the snapshot field would not add that behavior. The general editor fallback replaces the product row via retire/introduce and requires explicit concurrency and undo validation before use for evidence.

Evidence freshness must account for the complete transitively referenced geometry, not only the root object's ID or its own immediate fields. Referenced geometry can change while the root is unchanged, and missing or cyclic references must not validate an old decision. The assessed class must similarly match the product's currently resolved series/class. The current occurrence counter expands references and reports failures, but it does not produce a canonical geometry revision or a recognition decision.

The ISO-09 and IFC Type 5 exchange assessments remain open. No schema, mutation, editor, persistence, runtime report or tests were changed in this pass.

## Catalogue Panel Compile Fix

The ISO editor now passes `TreeWindows::for_body(view_state, catalogue_panel::BODY_CATALOGUE)` as the catalogue renderer’s fourth argument, matching its signature and the hosted window used by the panel. A scoped source assertion checked the signature and call, and `rustfmt --edition 2021 --emit stdout` parsed the editor source successfully. This was not a crate build or runtime test.
