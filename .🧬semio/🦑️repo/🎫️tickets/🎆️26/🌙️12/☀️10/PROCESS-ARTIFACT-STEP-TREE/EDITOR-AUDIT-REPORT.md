# Editor Tree Audit

## Changes

- Removed the appended obsolete flat-timeline window tests from the artifact panel unit test. They duplicated helpers and the cursor test and referenced removed flat section constants and the old render signature. The preceding nested-tree window tests cover the same window and selection laws.
- Updated workpiece and mounted window assertions to inspect piece-keyed mesh instances rather than the removed `processed` mesh id.
- Replaced the old empty-then-restored linear replay test with a language-independent `workpiece-tree.json` case covering the stock cursor, two independently pickable split pieces, selection and hover, and isolation.

## Verification

- `repo show projects --json --graph-policy=current` failed: no serving sealed graph generation was published.
- `repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --test process3d_panels_artifact` could not be admitted: the host reported a maximum below 7000 MB. Cancelled while queued.
- `repo capacity run --memory=3500 -- repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-process-process3d-editor --tests` failed in upstream `semio-framework-value-native-schema` (`drive::Settlement` missing). A rerun after the upstream fix was cancelled after waiting more than ten minutes for capacity.

## Remaining interaction concerns

- The tree row menu does not offer per-capability placement: row actions share one argument map. The surface context menu provides installed capabilities, and selecting a row then using Add Step targets that piece.
- Other workpiece interaction cases retain prior single-stock and face-drag assumptions and need execution and reconciliation against the tree behavior.

## Active editor integration

The active editor package uses `✏️editor/🦀️.rs`; the parallel `🕹️play` tree is not its library entry. The active composition now declares and routes the existing select, isolate, show-all, rename, cursor and delete-branch commands, including bounded proofs and publication lanes. Its artifact and inspection projections receive the current cursor and isolation; its context menu resolves surface hits and selection through the shared panel implementation.

Contextual capability placement carries the hit piece id into `placeCapability` and atomically selects an available target when the capability arms. Menu cases assert hit precedence and address propagation, and an interaction case checks the selection in the published workpiece. Invalid or unavailable targets do not change selection. The unusable id-only Rename row was removed; Inspection retains its editable Label field, with a regression case for committing it.

The first native check was admitted and failed in upstream `semio-framework-value-native-schema` because `drive::Settlement` was missing. A rerun after the upstream fix uses `SEMIO_CACHE_PLACEMENT=checkout SEMIO_OFFLOAD=never` and was cancelled after more than ten minutes at the capacity gate. No editor compile or runtime test has completed yet.

## Active command convergence

The active editor's duplicate command enum lagged the shared placement code. Its 33 newer capability/member commands, typed action bridge arms, bounded proofs, retained routes and transient wrapper dispatch are now aligned with `🕹️play`. They are registered as non-palette internal actions/commands rather than incomplete interactive forms. The Add Step form now declares machine, capability and optional position; Set Stock declares its material. The clipboard callers forward the operation used for deterministic entity ids; the resumable contribution delivery uses its unit index to append subsequent units.

The follow-up check was cancelled after more than ten minutes in the repository capacity gate, including a memory-warden hold; it did not reach rustc. The initial rustc check failed upstream, before editor compilation. Consequently none of the active command integration, contextual targeting or regression cases has a passing native result yet. Browser acceptance and the independent geometry oracle are tracked by the coordinating agents.

## Final static audit

The active package's `lib.path` resolves to `✏️editor/🦀️.rs`, which includes the active retained route, editor implementation, placement transient, initialization and store modules. The 72 command enum ids match its retained route ids; the three combined action-bridge match arms cover both alternatives. The seven directly included non-test Rust files total approximately 240,475 bytes and 2,293 nonblank, non-comment lines, under the default 262,144-byte, 4,000-active-line and 32-file limits; the repository guard remains authoritative.

Fixed thirteen specialized placement handlers that lacked the new optional `piece_id` field. The obsolete `worldFaceDragEnd` route and tests were removed because the current workpiece explicitly publishes `faceDragActive: false` and has no face-drag dispatch; pointer placement remains. Updated the viewport fixtures to match that existing contract. The active renderer now forwards routed anchors and configured fixtures to the workpiece, and resolves selected ids through the same geometry/fallback helper used by the inspector.

This is a static audit, not a successful Rust build. The retained route oracle is maintained by the coordinator, and the old command-roundtrip sample still covers a subset of the full 72-command surface.
