# Projection Fixture Verification

The seven Draft 2020-12 fixture schemas are compiled by the repository's existing Ajv dependency. The route schema validates each input directly, including two rejected routes. SQLite independently evaluates 28 route, receiver, continuation, handoff, acknowledgment, and publication cases against their recorded expectations. The cross-input parameters pass schema validation. They still require a mounted actor to exercise the lifecycle.

Run from the repository root with `repo tools exec bun -- '<ticket>/projection-fixtures.mts'`. The updated script passed using pinned Bun 1.4.2 after the managed launch queued for memory and picked up the previous fixture script revision.

The React Wasm run for immutable source 19278b3d2985 exited 1. It reported three runtime-ops errors and six instance-render errors, plus admission timeouts on two DWG snapshot crates and actor-input. Runtime-ops and the stale instance-render media calls have since been repaired in the live worktree. The projection receipt owner is under repair. This fixture result does not verify a fresh browser activation.

The managed MCP schema test `projection-capture.test.ts` passed (1 test, 14 assertions) on source snapshot f15e12713c0c. It checks frontend schema and session frontier. The existing ignored GIS guest test is unmounted and refers to absent app-channel command/frame variants. The retained Begin wire fixture fixes tag 44 and encodes the receipt as four little-endian u64 words, each emitted as a varint. The other projection wire tags have no matching published contract in the sources checked.

The fleet independently traced these same four unresolved methods and sealed source 45fd03387a8d after removing the isolated staging chain. The normal Layout editor has no projection-capture references. Reconcile the shared build with that staging repair and reserve a full host projection transport implementation for its own acceptance scope. Following that decision, no wire changes were made. See [Fleet Projection Owner Investigation](../../../🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/projection-owner-investigation.md).
