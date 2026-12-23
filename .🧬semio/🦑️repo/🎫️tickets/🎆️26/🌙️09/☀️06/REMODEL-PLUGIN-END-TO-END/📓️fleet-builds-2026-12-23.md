# Remodel builds on the fleet, 2026-12-23

State 15:05. Diagnosis only: read-only, no build was started and no configuration was changed.

## Answer

The fleet is up, and units of this Mac have already run on it. The remodel builds never reach it, because our own scripts bypass it. A whole test or component build cannot run on another machine today.

## Why our units stay here

1. **Native tests (`🐍️cargo-*-test.sh`) never ask the fleet.** They pass `--config build.rustc-wrapper=""` and `--config build.rustc="rustc"`. The wrapper is the only code that offloads units or reads the unit cache.
2. **The component build has no fleet membership.** `🐍️playground-component.sh` builds from `~/.rb/pg` with `SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state`. That state has no `f/machine.json`, `f/cache-facts.json` or `f/identity`; they exist only in the live checkout (`.cache/f`). Log line 13:20:54: `no-endpoint no readable copy of the fleet facts`. The script also sets `SEMIO_UNIT_CACHE_REMOTE=off`.
3. **The scheduler does not accept the token of the environment.** The probe of `repo remote-execution status` answers `Unauthorized`. The offload code says the scheduler accepts the machine's own `submit` identity instead (`openOffloadSessionV1`). Naming the endpoint in a variable is therefore not expected to be enough.

## What `infrastructure` means

The counters in `.cache/f/offload-counters` add up over the machine's lifetime. `0 on the fleet` in the status is the number running now, not the number done: 8,415 units were offloaded.

The one event log with these errors that I found (`~/.cache/semio/native-fallback/u/x/offload.jsonl`, 21 and 22 December) has 156 units run remotely and 636 `infrastructure` fallbacks:

| Count | Detail |
|---|---|
| 265 | content store answered 507, store full (243 of them from the 30 s memo) |
| 252 | cache health endpoint answered an HTTP error (89 of them from the memo) |
| 108 | preparing the offer took longer than the unit is worth |
| 11 | timeouts, deadline, one damaged output |

The log covers 636 of the 58,813 counted events. The causes of the rest are not recorded in anything I found.

## Servers now

- Cache: `192.168.178.70:6094`, healthy, accepts our token. Port 6090 refuses connections; the published address is 6094.
- Execution: port 8980 open, 16 workers registered, 8 of 170 slots running, 32 queued (14:57).
- The cache holds units only briefly: 24.7 GB cap at 30.7 GB written per hour, median age 29 minutes. Units from a build hours earlier are mostly gone.
- Free space on the server 40.6 GB against a reserve of 29.8 GB. Below the reserve I expect the 507 answers to return (inferred).

## Machines

14:57: 23 known, 5 free, 13 busy, 4 offline (m05, m06, m12, m19), 1 without a sample (m09). Readiness, asked one by one at 15:03:

| Machines | State |
|---|---|
| m08, m10, m14, m16, m18, m20 | stage `native` fails; `tools`, `cargo`, `run` withheld |
| m13, m15, m21 | stage `tools` fails; only `tools` withheld |
| m02, m07, m17, m22 | refused by the launcher check (`stage-held`) |
| m03, m04 | readiness loop not running for 33 h and 56 h |
| m05, m06, m12 | no sign of life |
| m11 | not read (store read failed) |
| m09, m19 | not asked |
| g1-server | not known to the readiness store under that name |

## Whole builds on a worker: not today

- A worker runs a declared operation on its own replica of the live tree. `~/.rb/rm` and `~/.rb/pg` are not in it, and the session rules say the live framework does not compile.
- I found no operation that ships a source tree from outside the checkout. The mesh has a closed verb set without a shell.

## What single units could gain

Component build of 14:12 (`runs/wqOp9F0`): 952 units, 2,635 s wall, 2,009 s CPU in total, 2 jobs. Its report names memory as the cause of nearly all idle windows until 2,257 s.

| Units with at least | Count | Compile time |
|---|---|---|
| 0 s | 952 | 2,292 s |
| 8 s | 53 | 1,157 s |
| 15 s | 22 | 812 s |
| 30 s | 10 | 574 s |

A remote unit took 45 s in the median on 21 and 22 December, including transfer and queue. Only the 10 to 22 largest units are candidates. Estimate, not measured: at most about 13 of 44 minutes, less in practice.

## What is needed

1. **Component build, single units:** a decision by the fleet owner on how a source copy uses this machine's membership. The signing keys are in `.cache/f/identity` of the live checkout. I did not copy or link them into another state directory.
2. **Whole builds:** a live tree that compiles, so that the workers' `native` stage passes; or a fleet operation that takes a source snapshot.
3. **Cache reuse between builds:** more cache space on g1-server, or fewer writes.

## Native tests: possible in principle, not tried

These scripts start in the live checkout, so with the wrapper switched on, the normal lookup could find this machine's own membership there. No keys would have to move. Open points before a trial:

- It needs the build lock, which the component build has held since 15:00 with other builds waiting behind it.
- It needs other Cargo settings than the shared target `🗑️generated/b`, so a second target folder. The session rules forbid both, and 7.7 GB of disk were free at 14:57.
- The sources lie in `~/.rb/rm`, outside the live checkout. The module remap declines such units as `outside-workspace`, so they would not be shared through the cache. Whether they offload is unknown.

A trial needs a slot and an exception from the coordinating session: one small crate, own target folder, deleted afterwards.

## Until then

Keep `SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off` for the remodel builds.
