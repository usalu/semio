# Browser journeys status (generation3d)

Verdict: BLOCKED. No journey case has run in a browser. No product code changed. Every attempt to bring the app up was stopped by shared-infrastructure faults outside procedural.

## Attempts, in order
1. `repo journeys <suite> --all --offload auto` -> launcher only (native repo not installed at the time).
2. `repo "<…/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts>" journeys …` -> `Original native caller capabilities required` (`readNativeOwnerCapabilities`, via `withPlaygroundSessionV1` from `ActivationScript`): the plain script route gets no native-owner capabilities. `repo dev journeys` -> `unknown route`. Correct route: `repo journeys <suite> --cases … --offload never` (an install agent holds a queued run, pid 20719, log `journeys.log`; not duplicated).
3. Dev server `repo ./📜️script.ts dev playground generation3d react prototype` (port 6018), six starts, none reached listening:
   - 1-3 (`dev-server-crashed{,2,3}.log`): `Running broker schema differs from selected compiler source generation` (`requireAdmissionSchemaAtManifestV1`, admission/🟦️.ts:133; schema imported at load, compared with the file on disk that peers edit). Fixed by another agent (manifest wire-protocol digest).
   - 4 (`dev-server-crashed4.log`): peer's half-edited `🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:494`, duplicate `light` declaration. Peer fixed it within minutes (`dev-server-crashed5.log` is the one before).
   - 5-6 (`dev-server.log`): `cargo build --locked … -p semio-hub-procedural-component --target wasm32-wasip2 --unit-graph` -> `cannot update the lock file 🌎️hub/Cargo.lock because --locked was passed`. `🌎️hub/Cargo.lock` (Dec 5 20:58) is older than `🌎️hub/Cargo.toml` and many peer-edited framework crate manifests.
4. Lock refresh (`repo cargo --store=shared --configuration=prototype -- metadata --format-version 1 --offline --manifest-path 🌎️hub/Cargo.toml`, without `--locked`): my runs hit the capacity queue (timeout / killed for pinning old scheduler code); the coordinator's rerun (`hub-meta3.err`) ended `EXIT 1` with `cargo:owner-preparation failed (1)` after waiting on the edit-health gate (broken peer edits g1-m02/g1-m03/g1-m06) and the disk reclaim (16 GiB free, hard watermark 17.5 GiB). Lock diff against `hub.lock.before3`: 0 lines (unchanged). Earlier my killed run left one added line (`"semio-framework-diagnostic"`) in the hub lock.

## Existing journey coverage (read, not run)
- `examples` and `inspection` rows are UI-level only (accessible roles/names). Nothing covers evaluation/tessellation, widget edit, undo/redo or export.
- Observable already available: artifact panel node rows carry a localized status label (`node_status_label` in `…/🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs`: Evaluated / Error / Queued / Computing / Blocked).
- Matrix schema supports click/press/fill/expect with `exact:false`, `nth`, `within`, state `text`/`value`/`count`; label refs `g3d-terms:<field>`, `g3d-examples:examples[<id>].label`. Undo/redo currently appear only as command-palette labels (`palette.undo/redo` in shell chrome); the visible export control is unlocated until the app runs.

## Case results
mount en/de, examples en/de, inspection en/de: not run.

## Root causes found / fixes
- None in procedural: samplingEdges stall, `flow.extension-not-contributed`, guest epoch deadline not reproduced (the app never served).
- Infrastructure faults hit (all outside procedural, owned by others): schema-at-import broker check (fixed), duplicate-`light` scheduler edit (fixed), stale `🌎️hub/Cargo.lock` under `--locked` (open), journeys script lacking native-owner capabilities when run as plain script (use `repo journeys`).

## Remaining red / next steps
1. Refresh `🌎️hub/Cargo.lock` with the `metadata` command without `--locked` once edit-health is clean and disk is above 17.5 GiB.
2. Restart the dev server; run `repo journeys <suite> --all --offload never` (or bun on the three journey files against 6018 with one capped headless browser).
3. Add matrix rows geometry-rendered (node status "Evaluated" per example), edit→re-evaluate, undo/redo, export from the live accessibility tree; then root-cause samplingEdges / extension-not-contributed / epoch deadline.
