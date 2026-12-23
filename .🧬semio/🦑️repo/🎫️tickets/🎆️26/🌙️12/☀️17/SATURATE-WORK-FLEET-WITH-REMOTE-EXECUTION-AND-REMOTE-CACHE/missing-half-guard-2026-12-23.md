# Missing-half guard (23 December)

Stage: `~/.local/share/semio/missing-half-guard-stage/` (new module `🤝️shared-worktree/🧩️missing-half`, only new files). Not landed, not running.

## What it does
- `watch` / `check`: new journal puts and the hub's blocked promotion record are checked against live: missing files (TypeScript, Rust `#[path]`/`include!`, Cargo path dependencies and members), missing exports, a workspace that does not load.
- Names importer, put, sending machine; asks at most 5 machines (2 at a time) for the missing half and writes a landable stage.
- `place <key>`: the only step that writes live; refuses if live moved, the bytes are no longer the author's, or they do not add the missing name (or remove one).
- `sweep` (hourly inside `watch`): per worker, receive-only yes/no and files new or changed but unsent for over an hour, 240 folders a pass, resumed next pass.
- One blocker per sending machine; `status` prints English and German.

## Verified
- 10 tests (today's three cases, exports cross-checked with Bun, schema with Ajv, journal-to-placement, the sweep).
- Live, read only: detection 28 s on the first pass (12 h of puts), 0.3 s afterwards; `cargo metadata --no-deps` 7 s.

## Not done
- No type check (no hub slot), not run as `watch` or `sweep` on the fleet, never filed a blocker, `place` never run on live.
- Not in `repo fleet status`: that reader is in the Rust binary. The guard's `status` verb and the blocker list are the views until then.
- The hourly sweep sees one worker's tree only folder by folder; full coverage takes many passes.
- Rust: missing `use` names are not detected, only missing files.

## Found on live at 17:15 (`missing-half-findings-2026-12-23.json`)
- 43 dangling references (41 files, 2 exports; 19 from non-test importers), by sender: m02 12, m14 11, m01 7, m21 6, m22 5, m17 2.
- Root `📜️script.ts` imports `withOrchestratorCapacityV1`, which `🏗️build/🌡️host-capacity/🟦️.ts` does not export (sent by m02 15:07; m02's own copy lacks it too). Fails when a command takes the orchestrator path.
- `🌎️hub/🚀️local-bootstrap/👷️dev-owner` imports `validateAndPublishTrustedCandidate`; m01 holds the file that exports it.
- Some may be work still in progress on the sender.

## Receive-only workers (publish nothing)
m04 (last put 20.12 15:02), m05 (18.12 22:52), m06 (21.12 04:54), m12 (22.12 05:49), m13 (21.12 15:46). m08 and m11 did not answer.

## Added: the remodeling case (17:40)
- New kind `missing-feature`: a manifest asks a path dependency (direct or through the workspace) for a feature it does not declare. Symptom: the lock cannot be resolved, no promotion fails.
- 11 tests pass. On live it reports `testkit` of the remodeling reconstruct crate.
- Still not detected: an undeclared crate dependency used in code (`algebra`, `lie` here); the holder's whole file carries them.
