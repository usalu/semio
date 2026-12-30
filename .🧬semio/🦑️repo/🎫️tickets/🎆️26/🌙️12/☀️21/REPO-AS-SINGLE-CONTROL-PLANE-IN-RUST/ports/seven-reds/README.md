# 🧪️ Seven red suites: verdicts, patches, proof

All patches are cut against the live tree of 2026-12-23 and pass `git apply --check`; nothing is applied. Proof ran in a compile copy (chain + minimal-launcher + probe-orphans + preflight), one test process at a time. No type check yet; the Rust hunk is not compiled.

| Suite | Wrong | Patch | Proof | Chain |
|---|---|---|---|---|
| cargo-grant | neither: the compile copy lacked `rust-toolchain.toml` | none | 31/0 with the file | no |
| funded-plan | code: the TypeScript half was never written | `funded-plan.patch` | 4/0; gate 11/0 and 43/0, ladder 9/0, scaling 4/0, elastic 5/0, acquire 7/0, release 5/0, estimates 16/0 | no |
| growth-loan | value: growth wait 900000 ms, the law says at most five minutes | `growth-loan.patch` (300000) | 11/0; deadlines 10/0, growth 28/0, overhead-livelock 4/0, cold-class 8/0; admission 19/2 (the two need real Cargo, refused in the copy) | no |
| current-decision | code and test: no way to end the fresh evaluator, so three processes stayed | `current-decision.patch` (`close()`) | 6/0, no leftover processes | no |
| boot-schema-reads | code: two boot modules read another module's JSON at import | `boot-schema-reads.patch` (read at use) | 3/0; replica state 15/0, consent-stall 20/0 | no |
| retire ("flaky") | code, see below | `retire-resync.patch` | new case red 3/3 without, green 5/5 with the old case | no |
| attest drift schedule | stale compile copy: its attest schema was older than the chain's (no `decisions`) | none | attest 139/0 with the chain's current schema; the suite case does not exist on live | part of the chain |
| resilience roles | test: minimal-launcher adds `🎛️runtime` to every role and the case was not updated | `resilience-roles.patch` | 40/0 | **yes: only together with minimal-launcher** (applies textually on live, but would turn live red) |
| file-events budgets (found on the way, red on live) | schema: service `status` has a priority but no file-event budget | `status-file-events.patch` (120) | 2/0 | no |

## Cause of "retire"

The replica keeps its own retirement record for 2 s unless the record says retired. It can have read "no record" just before the retirement. If the retirement is undone inside those 2 s, the first publish round after the undo still sees "no record", starts no resync and publishes the tree written while retired over the fleet. The main loop already knew the record (it parked on it), but did not tell the cache. Fix: parking stores the retired record in the cache; a retired record is never reused, so the next round reads the store again. The Rust engine has the same cache; its held round (`publish_new_paths`) now drops the entry.

The new case makes the window certain by raising `ownRecordFreshMilliseconds` for its duration.

## Behaviour changes

- funded-plan: when a reservation is cut, job memory shrinks before the fixed block; a mandatory plan keeps its memory charged and is not scaled or lent. Rust admission still does not write `mandatoryMegabytes` and has no `fundedHostPlanV1` twin.
- growth-loan: a growth request waits 5 instead of 15 minutes.
