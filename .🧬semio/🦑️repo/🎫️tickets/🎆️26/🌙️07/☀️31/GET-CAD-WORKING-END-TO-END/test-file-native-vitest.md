# Native test-file Vitest routing

The `testfile-real7` worker snapshot tried to load a CAD Vitest configuration while routing an explicitly native Rust test. The worker did not have the Vitest package, so routing failed before the Rust suite started.

The current shared source already guards `readTestFileVitestOwnersV1` using the configured Vitest runner extensions before reading project declarations or loading configurations. This was present when investigated; no production change was needed in this lane. Native `.rs` and `.go` paths therefore do not request Vitest ownership, while eligible files continue through normal ownership resolution.

Focused Bun checks through `repo tools exec` passed:

- Existing native Rust/Go missing-Vitest regression: 1 passed.
- Added mixed Rust, Go and TypeScript regression: 1 passed, 3 assertions. It verifies one configuration load and TypeScript-only ownership. A policy override that makes native extensions Vitest candidates reproduces the missing-loader error; this is a counterfactual, not a literal rollback of source.
- Existing affected-walk Vitest selection and ownership regression: 1 passed, 11 assertions.

The canonical remote retry `real8` was launched separately by the ticket owner using live source; its result is independent of these focused checks. No Cargo build was started for this investigation.
