# 🔁️ Why this Mac publishes nothing (g1-m01), 2026-12-23

## Cause
1. **The daemon is receive-only since 20:44 local.** At 19:44:45Z it logged `daemon.unsealed` ("This binary is not a sealed one of the store … publishes nothing", `~/Library/Logs/semio-fleet-replica.log` line 55167). `publish_ground` then returns `unsealed`, so every publish turn returns in about 20 ms without scanning. `unpublished-edits.jsonl` shows these paths as `held-back`.
2. **The verdict is wrong.** The installed binary (sha256 `fb1d489bee6b…`) **is** sealed: `/Volumes/semio-store/v1/bootstrap/code/e13d499a7060…/sealed.json` lists it as `bin/repo-darwin-aarch64`. The boot check ran once, right after the restart, while the store was slow or unreachable.
3. **It never recovers.** The source has a 60 s recheck (`SealRecheck`, `🏃️daemon/🦀️.rs`), but the running binary predates it: it contains `daemon.unsealed` but neither `daemon.sealed` nor `sealRecheckMilliseconds`.

## Why no sweep completes
The directory and file sweeps get one 10 ms slice per loop turn (`sweepSliceMilliseconds`, `fileSliceMilliseconds`). Turns take 10 to 90 s because `follow` reads the slow NFS store (762 to 787 queued incoming). Even when publishing works again, new files that only a sweep finds would surface very slowly; watcher events and hints are not affected by this.

## Measurements
- One `sealed.json` read from the store: up to 27 s. A `grep` over all 777 seals: 105 s.
- `store_holds` (`🛟️supervisor/🔏️code/🦀️.rs`) reads every seal twice, so one check takes minutes on this store.

## Fix
- **Needs a daemon restart** (not done, per the task). The restarted daemon runs the seal check again; it succeeds if the store answers. If the store is still slow, the check may fail again with the same binary. Verify with `repo replica status` and the log: `daemon.unsealed` must not reappear.
- Long term (needs a native build and seal): ship a binary with the recheck; make `sealed()` try the snapshot named by `repo.digest` first and stop at the first match, so it reads one seal instead of 1554; give sweeps a duty-cycle budget per wall time instead of one slice per turn.

No code was changed, nothing was confirmed, restored or deleted, and nothing was written to the store.
