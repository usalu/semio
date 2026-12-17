# EN 1998 Workspace Manifest Repair

The formula catalogue evaluator member inherited pipe and tank evaluator crates absent from the workspace dependency table. Both entries now point to their existing crate manifests. The scoped `validate-en1998-manifest.ts` invokes Cargo metadata without building and verifies both dependencies resolve. No build was performed.
