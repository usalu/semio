# 🩺️ cachewedge, 26 December: why the shared cache server gets stuck

## Cause (measured)

- When the host store is over its cap in force, every write that is not an input lease goes through the `refuseOverCap` branch of `🗄️cas/🚦️guard` `admit()`. It called `casPinnedBytesSinceV1` once per write: parse the 14.8 MB pin file `remote-cache-live-*`, then `lstat` object by object. No sharing, no bound, the write's deadline ignored.
- One call on the live store, read-only: **71 s** at load 56. Its result equalled the whole offered amount, so the verdict was "refuse" anyway.
- Hundreds of writes did this at once and held all 614 slots. Load profiles show writes of 2,774 s and 3,077 s. Reads got 503.
- Jams began after the cap in force fell to 15.5 GiB with about 15 GiB held (15:06Z). They ended when the cap rose.
- Not the cause: `cache gc`, request bodies of clients that left (Bun 1.4.2 fails those reads, probed), signature workers.
- Inferred, not measured: that the jam of 14:10Z had the same trigger.

## Fix (stage `~/.local/share/semio/cache-wedge-stage`)

1. Guard: one pin walk per census, shared by all writes, again after 300 s in the background. A write waits at most 2 s from the start of the first walk, then counts everything offered as pinned (507 at once). `admit()` ends with the write's own signal.
2. Admission: writes hold at most 75 % of the slots and of the queue (460 of 614); reads keep the rest.
3. Self-check `🖥️server/🩺️stall`: a full set of slots (all, or the write share) with nothing finished for 120 s: the holders are named in the log (English and German), those older than 120 s are answered 503 and their slots return. No restart is built in.
4. `📏️sizing`: no byte bound is set before the index is read (see below).

## Tests (single files, on the overlay)

- New `📌️shared-pin-measurement`: with the old guard (only the test port added) 5 cases fail (200 and 800 walks instead of 1; the hanging case times out and the run never ends). With the fix 7 of 7 pass. Python model agrees.
- New `🩺️stall`: 7 of 7, including a real server whose writes hang on the host store, and a Python model.
- Changed expectation: the file-budget test in `🖥️server/🧪️tests` fills its 2 slots with writes, so it now sets `writePercentOfCeiling: 100`.
- Also green: remote-cache suite 42/42, host store suite 78/78, the guard, server, admission, budget, memory, load-profile, refusals and sizing files.
- Red without this change: `🌊️volume-relief` expects `relieveMachineVolumeV1` in the sidecar; the live sidecar does not contain it.
- Not run: typecheck, `repo land check`, Cargo (hub rule).

## Coordinator's questions

- No environment or policy setting outside the code avoids the walk. Only lever until landed: keep the store under its cap (free disk raises the cap).
- The pin of the dead server `43610` is not stuck: its file was already removed, own-server pins do not count against the blob bound, the listing was an older census.
- The 507s from 15:30Z to 15:34Z were not the cap: after a restart the sizing bounded the index before reading it (2.5 GiB minimum, because host free space is under the 64 GiB floor). The 507 line prints the host store detail, which is the wrong one for this refusal (not changed). Inferred from the timing and the code; the new sizing test covers the mechanism.

## Open, seen on the way

- With host free space under the floor, the derived index bound equals what the index holds, so each collection (to 9/10) can ratchet it down. The retention status counts 369,329 entries dropped for "budget". Not analysed further.
- The over-cap path "admit and evict" spends the census: after its first sweep, over-cap writes are refused until the next census.
- Client 192.168.178.169 held 462 to 500 connections. Which worker that is: not checked.
- While jammed the event loop was busy with `lstat` (process sample), consistent with the pin walks.
