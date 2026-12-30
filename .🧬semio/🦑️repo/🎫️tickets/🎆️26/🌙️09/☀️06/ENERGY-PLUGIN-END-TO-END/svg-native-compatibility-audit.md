# SVG native compatibility audit

Read-only source comparison; no native build was launched.

- The mounted fixture calls match the current SDK signatures: submit takes mutable app, port and context; poll takes mutable app, handle and context; retention takes the result by value; chunk reading takes a mutable terminal flag. The SDK reexports all four from artifact-app-laws.
- The snapshot returned by the mounted app's snapshot method is an owned A::Snapshot, so retaining it across mutable fixture calls is not a Rust borrow of the app.
- The reserved-tool factory macro supplies the admission methods for ArtifactReservedToolJob; Energy declares matching Payload and Job types. OriginalSourceBinding implements RetireOwned, and the framework provides RetireOwned for Option and Result.
- Energy calls the original chunk and seal APIs with their current signatures. Chunk pushes retain the page when they return false, and Energy retries while the page remains present.
- No definite compile, API, or borrow defect was established from the inspected source alone. Cargo remains necessary to verify the complete dependency graph and macro expansions.

Sources: Energy editor media-export, file-transfer, and mounted-bestest tests; framework plugin artifact-app-laws fixture dispatch, instance composer API, retained-command factory, and media producer; Remodeling mesh-export.
