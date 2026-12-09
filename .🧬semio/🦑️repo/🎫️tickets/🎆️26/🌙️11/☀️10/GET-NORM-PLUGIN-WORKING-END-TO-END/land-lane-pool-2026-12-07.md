# Land Overlay Lane Pool and Fair Queue (2026-12-07)

## Finding
The pool of warm overlays already existed (`land/🪟️overlay/🎰️slots`, `warm-0..N-1`, count 2). `repo land check` refused with exit 2 ("overlay of lane warm is in use by another run") because the pool had two slots, a third run found both held, and `landTakeOverlaySlotV1` threw instead of waiting. The final apply was already serialised separately: only the area locks (`landLockV1`) surround `landApplyV1`; checks hold no lock beyond their own slot. So the work was sizing and queueing, not a new serialisation.

## Changes
- **Policy (schema-first)**, `🎰️slots/🔣️.json` + closed schema: `count` 8 (declared ceiling), `minimum` 2 (the train's two), `perSlot {memoryMegabytes 4096, diskMegabytes 8192}`, `memoryShare 0.5`, `queue {directory, pollMilliseconds 5000, reportMilliseconds 60000}`. Schema is bilingual and rejects `minimum > count`.
- **Host-bounded size** (`landOverlaySlotSizeV1`): `max(minimum, min(count, floor(totalMemory x memoryShare / perSlot.memory), warmSlots + floor((freeDisk - reserve) / perSlot.disk)))`. Reserve is the platform's hard disk watermark from the host-capacity policy (`🧹️disk-watermark/🔣️.json`), not a new number. Warm slots cost no new disk. On this 16 GB machine with about 23 GB free the pool is therefore 2 to 3; a bigger host gets up to 8.
- **Taking**: `landTryOverlaySlotV1` (non-blocking, warm slot preferred, dead-pid locks taken over; `landTakeOverlaySlotV1` keeps the immediate refusal form).
- **Fair queue** (`landAwaitOverlaySlotV1`): a run draws a ticket (`<pool>.queue/<time>-<pid>-<count>`); only the live head ticket takes a free slot, so slots go in arrival order; tickets of dead processes are dropped; reports `{place, waiting, size}` at once and every `reportMilliseconds`; polls every `pollMilliseconds`; abort signal gives the ticket back and ends cancelled; the ticket folder is removed when empty.
- **Flow**: `landRunV1` awaits the pool and prints `overlay.queued` (en/de: place, waiting, size, "only the final apply is serialised"). `overlay.busy` text now says the whole pool is held (only reachable by the immediate form).
- **Warm and reusable**: unchanged; slots keep their marker and are refreshed in place, retained after the run.

## Tests
- `🎰️slots/🧪️tests/🟦️.ts` (7 pass): existing pick oracle, policy validation, take and release, dead-lock takeover (updated to the new policy shape), plus new:
  - pool size vs Python oracle `🐍️pool-size.py` (240 host/warm combinations) and floor/ceiling cases;
  - four runs side by side in a 4-pool, the fifth gets nothing; queue drops dead tickets;
  - queue with three waiters: progress reported (place 1 of 3, size), arrival order respected, a cancelled waiter gives its ticket back, freed slots go to heads in order, queue folder cleaned.
- Land flow suite: 76 of 78 pass; `a run removes the scratch overlay...` failed because my first ticket folder sat inside the pool folder, fixed by placing it beside the pool (passes now). Remaining failure `a type error in the overlay refuses the landing with the real compiler` times out at 180 s waiting for host memory capacity (the host was loaded by other agents: `[capacity] waiting ... not enough free memory`); unrelated to slots.
- stage-run 11/11.
- Promoted with `SEMIO_REPO_SEAL=promote repo`.

## Notes
- Tickets and polling are per host (shared `.cache` below the checkout); a replica machine has its own pool.
- Waiting is unbounded but cancellable and reports progress; a holder that runs for hours holds one of up to 8 slots, no longer the only one.
- The per-slot memory and disk figures are declared estimates in the schema policy; adjust them there when measured.
