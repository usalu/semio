# Fill preview delta transport (grid2d, grid3d)

## Status
- grid2d: compiled and first test run green for the fill laws (20 of 22 passed; the 2 failures were an unrelated `solve` command test and a test-isolation bug in my test, fixed afterwards). Final full run of the grid2d lib tests is pending: framework crates are in transit through the fleet replica (compile errors outside WFC files), retried every 15 minutes.
- grid3d: written, NOT compiled or run yet (build lane blocked by the same in-transit upstream errors).
- wfc2d / wfc3d: NOT changed. The same code does not apply: their payloads are `BTreeMap<slot id, Option<tile id>>` over a graph topology, scanned from `observed()` plus `domain_masks()`, with their own JSON codec and a different transient. They need their own ledger keyed by slot index (follow-up). The wfc3d `instances_delta_json` stub is therefore still a stub.

## Stage A (job side, O(changed))
- New `Grid2dFillLedger` / `Grid3dFillLedger` (fill tool file): live `decided` map, `touched` (cell -> value at the last published tick), unsent trace events, the 512 ring. `flip` is O(1); a tick costs O(touched).
- The O(cells) `payload_from_child` scan is gone from the tick path. The only full scan is `resync` after the child's backtrack counter changes (the engine records no flips on restore) and once at child creation.
- Payload is sparse: only decided cells; no `tile_id: None` cells. `progress.total` comes from the grid size minus masked cells. The trace is no longer resent whole: a delta carries only the events since the previous tick.

## Stage B (keyframe + deltas + fold)
- Payload fields added (schema `🧬️schema/🔣️.json` of both fill tools): `delta`, `run`, `revision`, `base`, `removed`, `decided`. Defaults keep old payloads valid as keyframes.
- Keyframe on the first tick, every `KEYFRAME_INTERVAL` = 64 ticks, and on the terminal tick (`done`/contradiction/fault). The terminal tick is a full keyframe, so `as_commit()` and `commit-fill` never read a delta.
- Consumer fold: `Grid2dFillFold` / `Grid3dFillFold` (keyframe replaces, delta applies only when `base == revision` and same `run`, otherwise ignored until the next keyframe).
- DEVIATION from the plan (Stage B.3): the fold is NOT a new transient mutation. The retained transient mutation machinery (`retained_set_record!`) derives its patch from the authored value alone, so a base-dependent "append tick" mutation cannot be expressed without framework work, and it would also fan out into ~10 files per artifact. Instead the fold lives in an ephemeral local-only process store (`Grid2dFillFolds` / `Grid3dFillFolds`, keyed by `(app_instance_id, run)`): the job folds every tick it publishes, the preview resolves a delta payload through it, and the job retires the entry on close. A new run of the same instance evicts the old one. Never persisted, never shared. If the fold is missing (late joiner), a delta is unpainted until the next keyframe (at most 64 ticks).
- Preview: grid2d `live_fill_payload` and grid3d `live_fill` / `live_fill_payload` resolve deltas via the fold.

## grid3d instances delta is real
- `Grid3dFillFold` keeps the painted set (decided cells overlaid by the latest trace event per cell, via a per-cell ghost index) incrementally and records the last tick's lane: `base`, `revision`, `count`, `changed`, `removed`. `lane_json` publishes exactly that through `instances_delta_json`; `instances_json` stays authoritative.
- Lane revisions are `run epoch + tick revision` (epoch step 2^24), so lanes of different runs never collide; a keyframe lane has `base` 0 (full generation).
- `preview_instances_delta_value` no longer O(n^2): HashMap/HashSet based; shared core `preview_instances_lane_value` / `preview_instances_lane_json` added in scene-internals / scene-projection.

## Fixture, oracle, tests
- Fixture: `✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️fill-delta/{🔣️.json,🧬️schema.json}`: 4 cases, 17 ticks (netting of a collapse+discard pair, keyframe boundary, backtrack resync, dropped tick with a base gap that must be ignored, 3D layers).
- Oracle: `fill-delta-oracle.py` (ticket folder). Independent derivation: diffs the live state against the last published snapshot (the Rust ledger records touched cells instead), folds the deltas, checks fold == snapshot. Ran here: 17 ticks / 4 cases pass. jsonschema (fixture + tick payloads) and numpy (index diffs) are used when importable; they are NOT installed for the system Python 3.9 and the repo's Python 3.14 env is not installed, so that part did not run here.
- Rust (grid2d and grid3d fill tests): fixture drives ledger + fold; byte budget (64x64 and 16x16x16 run, delta bytes <= 25% of dense baseline); job-level law that the ledger equals a dense scan at every published tick and the fold equals the registry fold; fold resolution; grid3d lane chaining. Two existing tests (`trace.len() == 512`) now read the ring from the fold, since a delta carries only new events.

## Not done / residual
- Keyframes are O(decided) every 64 ticks (amortised O(decided/64) per tick); `resync` after a backtrack is O(cells).
- wfc2d, wfc3d (see above); bitmap unchanged.
