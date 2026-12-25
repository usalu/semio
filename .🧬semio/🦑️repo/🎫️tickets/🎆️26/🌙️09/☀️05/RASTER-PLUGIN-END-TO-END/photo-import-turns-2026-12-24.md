# Photo import: why it takes so many turns (raster-colour, 2026-12-24, by reading l2, nothing built)

## What ends a turn
- `🎟️resource-policy/🦀️.rs:7` `preparation.maximum_items = 1024`: the limit that ends decode turns.
- One decoder "item" is one tiny action: 1 compressed byte of chunk CRC, 1 inflate action, 1 pixel, 32 bytes of output clearing (`🔲️pixels/📷️png/📥️decode/🏃️batch/🦀️.rs`). Unfilter and Adler run inside inflate, uncounted.
- Also checked per step: `INTERACTIVE_TURN_WORKER_WALL_US` 4 ms (`👷️job/🦀️.rs:261`), 256 pumps (`:258`), stage change (`👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:61-74`).
- Foreign formats additionally 256 items per step (`🪜️base64/🦀️.rs:409`), so 4 steps fill the 1024.

## Model: turns ≈ (PNG bytes + inflate actions + 1.125 × pixels) / 1024
Inflate actions are fitted (0.5–0.8 × PNG bytes on noise). Check against measured: flat 512 predicts 295, measured 294 (no free parameter there); noise 100 and 250 fix the inflate share.

| phase (noise PNG) | 1000² (PNG 1.59 MB) | 3000² (PNG ~14 MB) |
|---|---|---|
| chunk CRC | ~1,550 | ~13,700 |
| inflate | ~800–1,200 | ~7,000–11,000 |
| pixels | ~980 | ~8,800 |
| clear output | ~120 | ~1,100 |
| base64, publish, apply | small, not quantified | small, not quantified |
| total | ~3,500–3,900 | ~31,000–35,000 |

Receiving is one dispatch per 32 KiB chunk before the settle turns. Maintenance runs inside every turn.

## Anchor: 500² noise, 3.2 s in the browser dev build
Model: PNG 0.37 MB + inflate ~0.25 M + 1.125 × 0.25 M = ~900 actions k = ~880 turns, so ~3.6 ms per turn. Plausible for a host wake-up per turn; the browser turn count itself was NOT measured.

## Other limits, checked before 65,536 items
- Fuel per worker step: 4,096 (`📂️file/🦀️.rs:34`, `max_work_units_per_step`). Bounds one step (clearing costs 33 per action), not the turn: the pump runs up to 256 steps.
- Copy: 1 MiB per turn would have ended a turn at ~16k–32k actions (4k for JPEG entropy, 256 B each). The first patch missed this.
- Capacity, release: not consumed per action.
- Host turn (browser): fuel 50,000,000 and 100 ms (`DEFAULT_SHARD_BUDGET`, `🎭️actor/🧵️shard-runtime`). Its retained grant is the renewed stock; not measured in the browser.

## Change (`worker-turn-budget.patch`; replaces the first patch; not applied, not compiled)
- `MountedOwnerPolicyV1::worker_turn()`: items of 64 `preparation` steps, copy of 16; capacity, release, depth of one. `drive_typed_operation_worker` lends it to the turn; every step still gets `preparation` only.
- So a turn is ended by the existing 4 ms worker wall (checked after every step), 256 pumps, or 65,536 items. A step stays at most 1,024 items / 4,096 fuel / 1 MiB, so no new clock check is needed.
- Foreign decoders: the 256-per-step cap is removed (the step's policy items and fuel bound it). One step is one `advance` call; one item is one entropy cursor step, one IDCT pass step or one pixel, not a block or row.
- Harness: still lends one step per turn, so every existing cancel/undo-after-N-turns law proves what it did; `arm_host_worker_turns()` opts a law into browser-sized turns; a worker receipt may carry `worker_turn()`.
- New laws: a 256² import settles within 100 long turns; cancelled after one long turn it publishes nothing. The 3D task-resume cut law lends one step per cut again.
- After review (`review-worker-turn-budget-2026-12-24.md`): the unfunded-producer detector now asks whether a whole step was offered (`policy.restricted_by(offered) == policy`); a law covers a caller that lends more than one step.
- Limit of the existing laws: they do not exercise cancel or undo under long turns except the new raster law.
- Tests: 256² noise PNG settles within 100 turns (mounted); PNG ingress finishes in bounded steps and closes empty when stopped after 3 (the cancel token itself is not exercised). The turn bound depends on the wall clock in a slow debug build.

## Other users of the item limit
- Every typed operation's worker phase (all plugins; raster: paint, fill, filter, flatten, merge, select): more steps per turn, same step size. Faster where turns ended on items; progress once per turn (4 ms), cancel between turns, capacity unchanged.
- Raising raster `preparation.maximum_items` instead would have been wrong: a publication unit is bounded only by that grant (measured 11–14 ms at 1,024 items).
- Unchanged: publication, maintenance, close, media export submission (own drive), undo/redo (not a worker drive). Publication keeps its item limit and stays as slow as before.
- Risks: a plugin law that asserts per-turn progress within `preparation` for worker turns would need `worker_turn()`; the change is in the framework plugin crate, so it rebuilds nearly everything.

## 12-megapixel JPEG
Same job, same turn policy, different decoder (`decode_foreign`, then `orient`, then the same publish). Within limits (12 MP < 16.7 MP, 48 MB < 64 MiB, file < 16 MiB). Pixel conversion alone is ~11,700 turns at 1024; with entropy and IDCT probably 30,000 or more (low confidence, not measured). With the patch: hundreds to low thousands (not measured).
