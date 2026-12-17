# Multi-user coverage 2026-12-14 (U1, U2, U3)

## Result
- U3 presence: native tests green, 20 of 20 (`process3d_presence`), one real bug found and fixed.
- U1/U2 browser journeys: scenario matrix, journey, runner, receipt gate and independent oracle written and verified offline. The browser run itself did NOT happen: no Hub was served (`repo` dependency layer broken; `http://127.0.0.1:6022/` refused; the two-human journey additionally needs an owned local Hub from `repo ./📜️script.ts dev hub`). Verdict for the live journeys: pending.

## U3 presence (native)
The presence tests already existed (15 model tests, fixture `presence-peers.json`, TypeScript oracle). Added 5 store-level tests on the real `PresenceStore<Process3dPresence, Process3dPresenceMutation>`:
- `a_joining_peer_starts_at_the_default_with_an_empty_roster` (join, generation 0, empty peer roster, clean leave)
- `publishing_bumps_the_generation_once_per_batch` (camera and engagement publish, batch atomicity, empty batch, local read)
- `a_stale_publication_is_refused_untouched_and_retried` (stale generation refused, mutation handed back, roster untouched, retry lands)
- `a_connection_shortage_never_freezes_the_local_peer` (outage window from the fixture: local peer keeps publishing, replica lags only inside the window, one absorbed catch-up diff converges)
- `a_left_peer_refuses_late_publications` (leave = bounded retirement; later publish, read and second retirement refused)
Peer join/leave of REMOTE peers (roster upsert/remove) is private to the framework store and is covered by the framework's own peer tests; the editor adds no code there.

Moved the `process3d_presence` test target from the editor package to the presence package (`👥️presence/📦️packages/🦀️rust/Cargo.toml`, dev-deps `serde_json`, `semio-framework-pack-json`): the test needs only the presence crate, so it no longer compiles and links the editor.

### Bug fixed
`Process3dPresence` decoded from a frame without `cameraFov` produced `0.0` instead of the authored 45.0 (struct-level `#[value(default)]` uses the field type's default, not `Default for Process3dPresence`). A peer sending a camera-less frame would show a zero field of view. Fix: `#[value(default = "default_camera_fov")]` on `camera_fov`, one source for the 45.0 constant. Found by the pre-existing `the_json_decoder_enforces_the_declared_shape` once it ran (it had never been executed in this tree).

Run: `presence-cargo.sh` (native cargo, shared `native-tests` target), log `🗑️generated/mu-presence.txt`: `test result: ok. 20 passed; 0 failed`. First run before the fix: 19 passed, 1 failed.

## U1/U2 two-peer browser scenario
Scenario matrix `process-two-peer.json` (language-neutral): journeys edit (undo/redo/reload, Process typed witness), cross-undo (framework journey), concurrent (new), reconnect (short partition, Process witness) x locales en, de = 8 runs on one Hub.
- `concurrent` journey: `process-two-peer-journeys.ts`. Registers itself into the framework `JOURNEYS` table when loaded through `--edit-witness-module` (the runner imports that module before checking the journey name), so no framework file is edited. Both authors submit Add Step inside a 3000 ms window; both typed timelines must be identical with two distinct new steps; Hub head must advance by 2.
- German support: the Process witness (`✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts`) refused German; now reads `ID:` / `Art:` and `Schnitt|Bohrung|Anbau` via `processStepFromInspectionV1`, normalised to the language-neutral kinds; added `processConcurrentTransitionV1` and exported `readProcessSteps`.
- Driver `run-process-two-peer.py` (journeys/locales selection, `--preflight-only`, optional already-served Hub via `--hub --serve --admin-capability`), reusing `run-process-two-client-edit.py` which got `locale`/`witness` parameters (defaults unchanged).
- Runner registration in `run-chrome-scenarios.sh`: `two-peer[:journey[:locale]]` (env `HUB_URL`, `HUB_SERVE`, `HUB_CAPABILITY` for a served Hub). Existing `process-actions-*.json` untouched.

### Offline verification (all passing)
- `bun` (via `process-two-peer-bun.sh`, cached Ajv/fast-json-patch): witness suite 8 tests / 84 assertions, including new German inspection-text cases (`🏷️inspection-text.json`, oracle: independent tokenizer plus the labels read from the Rust terminology source) and concurrent transition cases (`🤝️concurrent.json`, oracle: SQLite).
- `test-process-two-peer.py`: 4 tests (22 concurrent + 5 cross-undo receipt vectors from `process-two-peer-receipts.json`, matrix shape, selection).
- `test-process-two-peer.mjs`: Ajv schema plus an independent JS receipt-law oracle agrees with every vector (`process-two-peer-bun.sh receipts`).
- `test-process-two-client-edit.py`: still 6/6. `--preflight-only` resolves all 8 browser commands.

### To run once a Hub is served
`V=d14 ./run-chrome-scenarios.sh two-peer` (or `two-peer:concurrent:de`); results `🗑️generated/d14-two-peer-*/status.json` and per-run `report.json`.

## Disk
Per coordinator: removed `🗑️generated/mu-build`. `🗑️generated/mu-target` (my first cold build) remains; it can be deleted by the coordinator or the next agent.

## Changed files
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🦀️.rs` (bug fix)
- same folder `🧪️tests/🔬️unit/🦀️.rs` (5 tests), `📦️packages/🦀️rust/Cargo.toml` (test target and dev-deps)
- `…/✏️editor/📦️packages/🦀️rust/Cargo.toml` (test target removed)
- `✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/`: `🟦️.ts`, `🧪️.ts`, new `🏷️inspection-text.json`, `🤝️concurrent.json`
- Ticket: new `process-two-peer.json`, `process-two-peer-journeys.ts`, `process-two-peer-receipts.json`, `gen-two-peer-receipts.py`, `run-process-two-peer.py`, `test-process-two-peer.py`, `test-process-two-peer.mjs`, `process-two-peer-bun.sh`, `presence-cargo.sh`; edited `run-process-two-client-edit.py`, `run-chrome-scenarios.sh`; this report.
- `Cargo.lock` may be updated by cargo for the presence dev-deps.
