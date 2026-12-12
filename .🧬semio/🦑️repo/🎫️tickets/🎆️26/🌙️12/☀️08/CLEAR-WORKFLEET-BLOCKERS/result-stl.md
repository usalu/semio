# Lane STL (12/11 Midday): m01 "apply stuck 6 h" / m06 "publish stuck 6 h"

## Finding
Neither daemon is wedged: both machines went silent, and their last `phase.json` is a frozen snapshot that REP read as a live stall.

Evidence (store `/Users/Shared/semio-store/v1/origins`, read 13:15):
- m01: `phase.json` and `attest.json` last written 06:48:51/06:48:53; m06: 07:03:21/07:03:26. Every live origin rewrites attest every few seconds (13:15). `repo fleet status --origin=` shows both as `offline`, `record 6.4 h, machine 6.4 h` (m01, stage repo-mcp 2/5) and `record 4.2 h, machine 4.2 h` (m06, stage native, attempt 170). The machine record (launcher) is as old as the daemon record, so the whole machine stopped, not only the replica daemon.
- m01 `phase.json` at its last write: open spans only 0.6-14 s old (8 parallel `apply:materialise`, `apply:stage-inputs` 13 s); queue 305943, 25 turns, apply running.
- m06 `phase.json` at its last write: `turn:store` 217 s, `publish:outbound` 35 s old (a normal turn); its segment 143 was still growing at 07:03:24 (events at hlc 1796969004214, i.e. publishing ~1400 events/turn), so it was making progress when it vanished. No `apply-stall.json` exists for either origin.
- Both are NOT retired (REP's note); the "6 h" is the age of the last record, not a duration inside one step.

## Why the code already bounds both steps (no new wedge found)
- TS `🔁️replica/🐕️apply-stall`: `boundApplyStepV1` bounds every worktree await (`apply:materialise` etc.) at `stepMs` 900 s with typed `apply-step-timeout`; the stall watchdog (`staleMs` 1200 s, behind>0 and unchanged cursors/queue/publish-round token) writes `apply-stall.json` and restarts the daemon (`applyStallTokenV1` counts finished publish rounds as progress). Rust daemon twin has the equivalent (`apply-stall` record/turn deadlines).
- A process whose event loop is blocked cannot write attest; that case is what the launcher's supervisor wedge check (`ready-wedge.json`, SIGTERM then kill after 90 s silent while the machine lives) covers. Here the launcher itself is silent too, i.e. machine asleep/off/offline, which no in-process bound can fix.

## Done
- Diagnosis only; no source edits (a fix would have been speculative). No overlap with REP's edits in `🔁️replica/🟦️.ts` / `🏃️daemon/🦀️.rs`.

## Verified-by
- Read store records (phase, attest, head, replica-errors, segments mtimes, service-failure) of m01, m06 and mtimes of every origin's attest; `SEMIO_LANGUAGE=en repo fleet status --origin=g1-m01|g1-m06`; read apply-stall schema/policy and the TS bounds.

## Not done / follow-ups
- Not run: any test (nothing changed).
- Tooling note for readers of `phase.json`/rep-backlog: judge a phase record only together with `atMs` age vs now; an old record means offline, not stuck. These two need a physical/remote restart of the machine (power/network), then they catch up (m01 queue 306k, m06 399k, apply ~120 ev/s = ~45-55 min). m06's local tree also has 5397 modified/5876 staged files and 16251 `blocked` counts (store-ahead on old tickets) which will slow its first publish after return.


---

# Lane STL (12/12 02:44-03:12, second assignment): why the alive old-native workers' cursors are frozen, and the store-side upgrade lever

## A. Why the cursors do not advance (proven with the real old binary)
Three stacked causes, all on the reader (old native `5b809c526004`, built 12/11 10:36) side, triggered by a store-side record WE wrote:

1. **Retirement fence = full park.** Lane SW wrote `retired.json` (`retired:true`, 12/11 18:34) for m02 m03 m05 m08 m10 m11 m12 m14 m15 m16 m17 m18. The old daemon reads it and parks: no follow, no apply, no cursor move, but attest keeps refreshing (`sync:true`, `fleet.tick` runs while parked). The store's own schema text in the binary says so ("publishes and applies nothing until `retire --undo`"). Evidence:
   - Experiment (`exp/`, scratchpad): old binary, two origins on a scratch store. Control: origin B applied A's `c.txt`. After writing `retired.json` (retired:true) for B, A's `d.txt` was never followed (B cursor stayed at the byte before it, 30 s). Removing the record, B caught up; a `retired:false` record caught up too (`e.txt`).
   - Store: m02/m16/m15 cursors on `g1-server` segment 1461 point at events written 18:34:00 / 18:34:25 / 18:36:31 = the second the record appeared; m18/m03/m14/m08 at 01:58/01:10/01:05/00:11 = their last daemon (re)start (`open` catches up once, then the retired branch parks).
   - Deadlock by our own rule: `sw-retire.ts undo` demands `publishCode>=2` and `incoming<=200`; a parked old daemon can never drain `incoming`, so the undo condition is unreachable. m05 (newer TS code, `turn:follow-retired`) is the only retired worker that applies.
2. **Whole-queue disk rule (old `follow_slice`).** The old daemon sums the bytes of EVERY queued put and refuses to apply anything unless `free - sum >= reserve` (>= 2 GiB + 1 %); the tree is 21.7 GiB (887k puts). Seen live after un-retire: `failures: disk-short` on m08 (12.9 GiB free) and m10 (13.1 GiB free), cursors followed but nothing applied. Same for m16 (0.5 GiB), m18 (4.1 GiB). Only a code change fixes it (`follow_within` + per-item `room` is already in the working tree, i.e. new binary). Not a store-side lever.
3. Per-worker extras unchanged (m02 `health` write failures 1100+, m10 EACCES, m03 apply not draining after un-retire, m15 attest only every ~90 min).

No format problem was found: no new record schema, `event-pins.json`, `native/`, state partition or snapshot format is read (or mis-read) by the old reader in a way that stalls it; `retired.json` is read exactly as the schema defines.

## B. The upgrade lever the old code honors (proven end to end with the real old binary)
Old `Updater` (`🏃️daemon/🔄️update/🦀️.rs`): the attester takes the digest of the WORKER'S OWN worktree native sources (`NativeProbe`, sha256 over `🧰️framework` `.rs`/`Cargo.toml`/`.json` + workspace manifests), asks `canary::decide` (admitted at once when a sealed store snapshot of that digest holds `files/bin/repo-<target>`), then `native::fetch` copies `<store>/v1/bootstrap/code/<digest>/files/bin/repo-darwin-aarch64` over `native/repo` (self-check, rename, `repo.digest`), then restarts.
- Experiment `exp2/`: entry dir with the old binary as `native/repo`, worktree whose native digest is D, store holding `bootstrap/code/D/{sealed.json,files/bin/repo-darwin-aarch64 = current 70.7 MB binary}`: within 9 s `native/repo` became the new binary (70749696 B) and `repo.digest` = D, daemon logged "Restarting for new code". The lever works on the old code with `SEMIO_FLEET_ENTRY_DIR`/boot entry, no operator.
- Published for the real fleet: `<store>/v1/bootstrap/code/bea252ed7e7ef327e08ab6e9bd80fa0e5b07380f3e75e74c03c12056d59b9848/` (sealed, sha 882bce17ff9a = the `v1/native/darwin-aarch64` record, 70749696 B; script `🗑️generated/stl/publish-source-snapshot.py`, idempotent, re-run after every install flight: it reads the newest native record). bea252ed is the native source digest of the flight 56 cut and still the digest of the g1-server tree (attest `pending: null`).
- Condition for a worker to use it: its worktree must be fully applied AND the native sources (`🧰️framework` Rust/schema/Cargo files) must still hash to D at that moment. A worker that finishes applying while a peer edited any Rust file computes D' with no snapshot: it waits (`Mixed/Turn`, then `no native code of D' in the store and this machine does not build`) and never adopts. m03 already shows this live: attest `pending` code 5eaac80e (its stale tree) `waiting ... g1-server goes first`. I deliberately did NOT publish the new binary under a worker's stale-tree digest (the digest names the sources the binary was built from; that would be a false seal).

## What I changed in the store (all reversible with `bun sw-retire.ts <origin>`)
- Lifted retirement (`undo force`, `by g1-server`) for g1-m14 only and left it lifted: 76 GiB free, old native, publishCode 2; verified following + applying (cursor at head, incoming 489789 -> 474732 in 15 min, about 24 items/s, files 123k -> 139k), no put of its own in 15 min.
- Tried and re-retired after observation: m08 (7 `.git/objects` puts, disk-short), m10 (651 puts, ALL content-identical to the previous head per path: checked against every origin's newest event; no overwrite, `lost/` empty; disk-short, no apply), m02 (only `.git/objects` puts, apply 300 items in 5 min with health failures), m03 (follows, but incoming stuck at 146.6k), m15 (no reaction, attest every ~90 min).
- Published `bootstrap/code/bea252ed...` (above).
- Unchanged: m05, m11, m12, m16, m17, m18 stay retired (m05 flushes/applies on newer code; m11 publishCode none; m16/m18/m08/m10 fail the whole-queue disk rule so lifting only produces noise).

## Estimate and risks
- m14 needs about 5 h at the observed rate to drain 475k items; after that its native digest is the server's current one. It adopts the new binary on its own only if a snapshot named exactly that digest exists then. Keep `bootstrap/code/<current D>` fresh: after each install flight run `python3 🗑️generated/stl/publish-source-snapshot.py`; and do not edit native Rust/schema/Cargo sources between that flight and m14's adoption (or re-run after the flight that covers them).
- Unattended risk: m14 is un-retired and publishes. Sampled so far it published nothing in 15 min. `🗑️generated/stl/guard.py g1-m14 <rounds> <seconds>` audits its new puts against the newest prior head of every path and re-retires on the first differing put; it must be run by a lane in the foreground (a Monitor/background child would die). If nobody runs it: `bun sw-retire.ts g1-m14` re-parks it.

## Operator lines (truly impossible from here)
- m08 m10 m16 m18 (and any worker with free disk below about 25 GiB): old code cannot apply a 21.7 GiB queue; boot install from the pinned snapshot (line in `operator-actions-1211.md`), then boot v25 + new binary (per-item room rule). Until then lifting their retirement is pointless.
- m03 m02 m15: one operator-free retry is possible after m14 proves stable (`bun sw-retire.ts <origin> undo force`, then watch with `guard.py`), but m03 does not drain its queue and m02 has `health` write failures: expect no progress without a local look.
