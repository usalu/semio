# Failed Snapshot Source Drift Candidate

The managed Cargo failure can lack a compiler artifact for the failed package. The draft records error package IDs from the actual Cargo JSON stream only when the exact ID matches a first-party admitted graph unit. The admitted inputs of those units come first, followed by their graph dependencies, and then the rest of the authenticated admitted roster. Diagnostic paths never authorize a read. Every candidate must independently match both the admitted digest and authenticated snapshot row before a stable controlled physical origin read can prove drift. The existing typed origin-drift signal is returned only after a stable mismatch; cancellation or inconclusive reads preserve the ordinary failure. The ceiling is the existing source-drift schema `maximumInputs`, not a new literal. A verified unrelated admitted edit can still trigger a retry during fallback, and entries beyond the cap may be missed.

## Actual failed package

The workspace graph is admitted before compiler spawn; the plan hands all workspace unit `sourceInputs` to capture. With no source retention, capture fills `admittedDigests` immediately from that iterator. With retention, `captureAdmittedCargoSourcesV1` fills it before spawn. The real publication crate entry mounts `📥️lifted/🧵️operation-wire/🦀️.rs`, which mounts `🧳️receiving/🦀️.rs`, which declares `#[path="pack-value.rs"] mod pack_value`. The focused test executes the real Rust source-closure reader on the live publication entry and confirms that this file occurs in the resulting closure. This validates current source and the actual reader, not the contents of the historical snapshot graph. The error package has that module under its own admitted unit even if Cargo emits no success artifact.

## Verification

Managed focused Bun run: 7 tests passed, 33 assertions. Coverage includes actual controlled physical reads, the live source closure, compiler-message package selection, forged foreign diagnostics, dependency and relevant-before-unrelated ordering, more than 4096 preceding unrelated inputs, inconclusive reads, cancellation and the SQLite selection oracle. The draft passes `repo tools exec --light git -- apply --check` without modifying the tree. `repo test-file` was stopped after its edit-health gate waited for unrelated broken edits. The patch remains ticket-only and has not run through a full Cargo build.

## Production Regression Package

The draft patch includes `📥️source/👁️drift/🧪️tests/failed-origin.test.ts` importing the actual production helper and a language-neutral `failed-origin.json` fixture. The test-only mirrored helper matches the patch helper byte for byte. The production suite excludes the historical live-tree source-closure probe, which remains in the ticket suite. The helper has no caller-provided scan cap: it always applies `limits.maximumInputs` from the existing source drift schema. The diagnostic collector runs only when live origin and authenticated snapshot rows are present. Managed ticket-only tests pass 7 tests and 33 assertions, including the hard cap. The complete patch passes `git apply --check`; the production suite itself awaits applying the patch.


## Applied verification

The production patch and regression fixture are applied. The production helper suite passed six tests and 32 assertions, including the independent SQLite predicate and physical file observation. The actual Hub process started before the patch and has not exercised this failure path.
