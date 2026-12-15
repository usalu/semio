# 🧭 Workfleet blocker status, 2026-12-15 11:07

## Reached the workers (flight 86, landed 05:11)

| Blocker | State |
|---|---|
| Daemon test red (flight gate) | Fixed, landed |
| Repo-cli hooks, prelaunch and entrypoint fixtures | Fixed, landed |
| Native-build routing cleanup class | Fixed, landed |
| Cold-start capacity backfill, lane-loan reason | Fixed, landed |
| Kin lanes, fleet cargo check, unit-cache wiring (CLN) | In tree; reaches workers with flight 87 |

Fleet after flight 86: m03, m12, m14, m15, m17 and g1-server adopted and synced. m06, m08 and m20 adopted but still draining.

## Fixed and verified, waiting for flight 87 (green list running now)

| # | Blocker | Fix | Evidence |
|---|---|---|---|
| 1 | The replica undid deliberate reverts (ring hold), including cross-machine reverts | Ring base-is-head rule, unverified register flag, vouching removed, echo-guard stamp rule | Engine 167/0, daemon 48/0, tiers 29/0 and 432/0, oracle 210/0 |
| 2 | Mesh gates died at import (missing detach module), so m13 and m17 were "unreachable" | Gate installs its full import closure; boot 44 makes dead gates heal themselves | Mesh 37/0 incl. real sshd, entry 0 drift |
| 3 | Lane-spelled paths through symlinks broke builds (held store, compiler wrapper) | Canonical store and cache root everywhere (`store_of`) | Producer test 1/0, seal 19/0 |
| 4 | An orphaned consent probe spun at 50–80% CPU for 11 h | Probe exits on disconnect; `end-orphans` gate verb | Consent 6/0, mesh 37/0 |
| 5 | Grant format 10 written live blocked every `repo cargo` on this host | Reverted to format 9, bad rows removed; reader-first rollout designed for flight 88 | Capacity 62/0, contract crate 27/0 |
| 6 | Change-set marks would reach old parsers on parked machines | Explicit park/unpark, `sync-off` gate verb, lift gate needs protocol 4 | Park 3/0, roster 4/0 |
| 7 | Disk-image resize failed with EAGAIN | Resize waits for the holder (injected probe and clock) | Detach 21/0, shard 33/0, funded 9/0, grow 8/0 |
| 8 | Disk: 10.5 GB unowned scratch, unbounded run logs | `test-scratch` gc area, 8 GiB run-log budget, faster gc measure | Disk recovery 31/1 (1 routed), unit 5/0 |
| 9 | Framework warden imported the repo product | Injected doors and policy | 15/0, Vitest 3/0 |
| 10 | Slow, flaky boot-entry tests | 358 s down to 41 s, ports injected | 5 files green |

## Not solved yet

- **Flight 87 hasn't flown.** FLY83's green list is about halfway through. None of the fixes in the table above are on the workers yet.
- **Machines that need an operator:**
  - m07 needs roster enrolment.
  - m01, m05 and m19 are silent.
  - m04 is not in the roster.
  - m02, m10, m16 and m18 are parked in the store but still run old code with sync on. They need `sync-off` after landing, or a local pause.
- **Type debt:** 13 typecheck errors from MEM's revert, now fixed. The whole-library count still needs one more run to confirm 0.
- **Leaf pass (CRT):** it runs one workspace at a time until flight 87 lands. About 9 workspaces are green and many still need checking.
- **For flight 88:** follow-share, broker-fairness, the reader-first format-10 rollout, and install cancellation (the root ignored SIGTERM).
