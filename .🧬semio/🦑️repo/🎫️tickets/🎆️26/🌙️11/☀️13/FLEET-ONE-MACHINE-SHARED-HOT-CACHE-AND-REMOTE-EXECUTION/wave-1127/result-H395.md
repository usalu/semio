ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H395/stage (gate check pending: rerun queued after a typing fix in the new test; independent)

# H395: the cas volume reached 100 % although collection should have started at 48 GiB

## 1. Why automatic collection did not run (read in code and on the live store, no live log existed)
- Who collects: (a) the fleet cache server's `enforceTimer` (every 30 s, `casEnforceTickV1`, single-flight flag `enforcing`), (b) the guard of every writing process (`admit`/`admitSync` start a background collection only inside that process; builds are short-lived), (c) the unit-cache retirement and manual `repo cache cas gc`.
- Defects found:
  1. The tick began with `guard.remeasure`, a full walk of the store (143k objects) whenever the usage figure was older than 120 s, and only AFTER it came the emergency sweep (partition below reserve). Live store at 15:20: `usage.json` last written 14:35 (a `measuredAtMs` 14:38), `census.json` 14:28: no sweep or collection finished for 50 minutes, so the walk (under load 45-60) or a restart of the sidecar (code edits restart it every few minutes) always came first. The sweep that would have freed 24 GiB unreferenced + 3.6 GiB expired never started.
  2. No deadline anywhere: a hung tick keeps `enforcing=true` forever, so no later tick runs; a hung collection holds the single flight of the guard.
  3. No write-triggered start: only readers asking (`admit`) start a collection; `account()` (every write) never looked at the start watermark, and a short-lived writer dies with its background collection.
  4. The stale-lock rule itself is correct (dead pid or `atMs` older than `lockStaleMs` is reclaimed; the sweep also runs lockless): now pinned by a test, no code change.
- Not proven: the exact event of 15:00 (nothing logged the cause); the live sidecar needs the landing to confirm. The three defects above explain a collection that never starts while the volume fills.

## 2. Staged design (schema first, pure core, independent Python oracle)
- NEW `cas/🔔️watermark`: `decideCasWatermarkV1` (pure: volume below reserve > unknown store (measure) > store above cap > store above start `highWatermark x cap`) and `createCasWatermarkV1` (trigger): `note(bytes)` on every write schedules ONE cycle after `watermarkDebounceMs` (2 s) when the facts at hand say sweep; `tick()`/`start()` run a cycle every `watermarkTickMs` (60 s) on freshly read facts; a cycle sweeps unreferenced + expired first (all of them, no step bound) and runs the full collection only when still above the start; single-flight, a flight without progress for `watermarkStallMs` (10 min) is cancelled (its pending port calls are abandoned) and replaced; a cycle that ends above the start (all held) is not repeated by writes before the next tick; never throws.
- Policy (schema + type + validation): `watermarkTickMs`, `watermarkDebounceMs`, `watermarkStallMs`.
- Guard: `guard.watermark` (facts from the measured partition and the usage figure, treated as unknown when older than `usageMaximumMilliseconds`; sweep = `guard.sweep` unreferenced-only without lock; collect = `enforce`), `account()` calls `note`; `casEnforceTickV1` runs one watermark cycle FIRST and bounds the remeasure walk by `watermarkStallMs` (it no longer holds back the sweep). Injected `collect` ports (tests) keep the old flow.
- Remote-cache server: each enforce tick carries an AbortSignal deadline (`watermarkStallMs`) and a stalled tick no longer pins `enforcing`.

## 3. Tests (all new in `cas/🧪️tests/🔔️watermark/`)
- 80-row fixture + Python oracle (`🐍️.py`, `🔣️.json`): verdict table equals the oracle and frozen values.
- Injected facts: the incident (63.6 GiB held, 53.5 cap, 32 MiB free: sweep only, no full collection); sweep not enough -> collect once, no repeat by writes before the next tick; no schedule below the start, a burst of 100 writes = one debounced cycle; periodic tick idle/non-idle; single flight; unknown size measured once; stalled cycle cancelled and replaced; failing port never throws.
- Real files: tick on a root whose volume is below its reserve removes the old unreferenced objects (sparse 5 GiB files) and keeps the young one; `account()` alone triggers the sweep (debounced); dead-pid lock, silent live holder past `lockStaleMs` taken over, fresh live holder keeps it.

## 4. Proof
- Overlay (APFS clone of 🧰️framework + stage), bun, nice: new tests 11/0; existing cas main 76/0, guard 26/0 (incl. volume-relief, full-disk); remote-cache server admission 5/1: the one red (`a 507 names the bound…`, expected 507 got 200) is red identically on the LIVE tree (baseline), not caused by this stage.
- `repo land check` (wrapped, slot, clone overlay): see line appended to coordination.md.
- Not run: the live fleet with the stage, Windows/Linux, a real full volume.

## 4b. Sizing against the measured refill (coordinator, 16:00)
- Refill seen: ~15 GiB in 45 min = ~0.33 GiB/min (5.5 MiB/s). Start watermark 0.9 x 53.5 = 48.2 GiB; the volume hits its 9.96 GiB reserve at 73 GiB used, i.e. 25 GiB (about 75 min at that rate) above the start.
- Triggers: a write over the start starts a cycle within 2 s; the safety tick every 60 s costs at most 0.33 GiB of growth per miss; a cycle that ends above the start (all held or pinned) retries every 60 s; a hung cycle is replaced after 10 min (3.3 GiB at this rate). The sweep takes every unreferenced and expired object in one pass (no 4 GiB step), so one cycle frees the whole 24 GiB backlog. The 10 min stopgap loop (T/scripts/cas-tick) becomes redundant once landed; keep it until the sidecar runs the stage.
- If the refill is mostly pinned (remote-cache pins, H324) the sweep cannot help: that is the H324 ceiling, not the trigger.

## 5. Open
- Measure after landing: `usage.json`/`census.json` mtime must stay below ~2 minutes while the store is above 0.9 x cap; `repo cache cas status` store vs cap. The unit-cache holders and the remote-cache pins (30 GiB at 14:28, H324) are not collectable here; a store whose protected part exceeds the cap stays above the start and is only retried at the tick rate.
- Delete `$HOME/.l-H395` when the lane ends.
