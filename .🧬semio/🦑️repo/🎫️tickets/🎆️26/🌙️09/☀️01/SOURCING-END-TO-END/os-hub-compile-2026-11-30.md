# os-hub-compile 2026-11-30 (paused at coordinator request)

## State
`semio-os-kernel-db-artifact` now compiles (86 errors -> 0). `os-hub` is NOT green yet: the build was stopped mid-run (cargo paused for wasm build 17), so no new error count exists past the last fix. No tests run (`semio-os-kernel-db-artifact` is not a hub-workspace member; must run from the root workspace). No os-hub binary yet. Wasm: not needed by these fixes (native-only crates), except the regenerated stdio composition files below.

## Fixes (all ports/visibility, no behaviour change)
- db/artifact: `authority-and-journal-sink` `close_step` ported to `(body, &mut RetainedAllocationEffect) -> OriginalRetirementPoll` via `RetirementPollExit::settle`; `authority-impl-and-terminal-job` and `engine/handle/artifact-handle` recovery generics now use `StoreState + ArtifactPack + ArtifactStoreSnapshot` / `StoreMutationFor + ArtifactCanonicalJsonTree` (as the contract crate); `contract/durable-group-recovery` `ArtifactDurableGroupRecoveryTargetSharedV1` made `pub`.
- db engine: `PagedBytes` payload accounting (`retained_bytes().allocated_bytes()`) in handle submit-admission; `Future::poll` qualified in catalog-shutdown; private->pub types in catalog-create/capability-open/catalog-read/catalog-bootstrap and `EngineQueryRetirementReservation`.
- db root: `storage::claimed_backend` re-export gated on its `claimed-backend-laws` feature.
- plugin/host/wake root+policy: `pub(super)` -> `pub` (3 fns), added `semio-framework-trace` dep.
- hub: trusted-catalog (`OwnedRuntime::new(default_now_us)` + `semio-framework-job` dep, `GUEST_CODEC_BUDGET` aliased to `semio_plugin_host`'s, `apply_ops` builds its own `EntityIdentityAuthority` inside the worker closure), inference binding trait gains `ArtifactCanonicalJsonTree` on mutations, inference contract `oneshot` import, creation-service `DocumentDirectory` import, access-grants types `IntoResponse` import.
- vcs plugin: `io::{binary,text}::diff` moved into the inferences crate mirror (orphan rule), tests mirror re-exports them.
- Regenerated gitignored stdio composition (`prepareStdioComposition`), the tracked native-codec-factories/native-catalog are the generator's own idempotent output.

## Remaining
Unknown: last build was in `semio-hub-ledgers`/later crates after the access-grants fix, still compiling (no error seen yet). Then: os-hub build, root-workspace `cargo test -p semio-os-kernel-db-artifact`.
