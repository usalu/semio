# Worker readiness round 4 (2026-12-20, 04:00 to 06:00 CET)

Roots: `SC` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar`, `FS` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status`.

## 1. "incompatible" (m08, m12, m16, m20, m21): the heal never builds

Meaning (`greenSelectV1`, stage `incompatible`): of the verified green receipts of the host class, none has all five contract digests (`GREEN_CONTRACTS_V1`: cargo request schema, dependencies schema, tools json, host-capacity schema (ledger subtrees named by `x-contract`), build policy `hostCapacity` shape) equal to those of the worker's checkout. A worker whose live tree cannot be promoted (source `adopt`) never compiles, so it refuses with `adoptRefused`. Measured with `green-census.ts` (this folder) against `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64`: all 24 receipts differ from the checkout; the newest (g1-m17, 02:39Z) differs ONLY in the host-capacity ledger digest, the schema file was edited at 03:05Z. A behavioural edit of a contract legitimately needs a new generation; the binary refuses a stale one, so adopting an incompatible receipt is no option.

Root cause: the republish (heal watcher, `SC/🚦️ready/🩹️green-heal`) never reached the claim. All 17 `v1/origins/*/green-heal.json` said `settling` for the set `7458d82e`, and `v1/fleet/green-heal/` did not exist (no claim ever). Two defects:
1. The quiet window keyed on `ports.tree()`, the listing of the WHOLE replicated tree (the same defect that held the stages, fixed there in `stage-quiet`); with 50 machines writing it is never quiet for 120 s.
2. The 30 min upper bound (`settleMaximumMilliseconds`) was counted from the first look of the running role (`waitingSince` in memory). The readiness role restarts on every edit of its closure, so the bound restarted each time and never expired.

Fix (schema first, pure rule + vectors + independent oracle):
- `greenHealNeedSinceV1` (new, `🧪️vectors.json` `needSinces`, `🐍️.py`): the need began at the newest edit of the contract files (clamped to now); the real port reads their mtimes, so a restart no longer restarts the bound, and a contract edit older than 30 min builds after the election stagger alone.
- The tree key of the watcher is the digest of the `repo-mcp` stage inputs (`ports.digests()`), not the whole tree (`GreenHealPortsV1.tree` may be async).
- Tests: `🩹️green-heal/🧪️tests` 19 pass (vector rows equal TS == Python; new test: a restarted watcher with an old need builds at once, a young need with a moving key still waits).

## 2. "scheduler registration could not be verified" (`FS/🩺️why-not-ready`)

The diagnostic roster read (`/status`, one signed request to the coordinator at load average 70+) had a single attempt and a deadline of at most 10 s. Change (policy `scheduler` in `🔣️.json`, `🧪️cases.json` `schedulerKept` 12 rows and `schedulerDeadlines` 5 rows, oracle `🐍️kept.py`):
- 3 attempts, deadline 5 s x load per core x (attempt+1), at most 45 s (`fleetSchedulerDeadlineV1`).
- Last good registrations are kept in `.cache/f/why-not-ready-scheduler.json`; when no attempt answers, a registration seen within 5 min stays `registered` (`scheduler.kept: true`) only while the worker's own agent vouches: `sidecars.json` of its store origin shows `build-agent` running, started before the observation, record younger than 90 s (`fleetSchedulerKeptV1`). An answered roster always wins.
- Test `🧪️tests` 11 pass (rule == vectors == Python; fallback, restart of the agent, missing registration).
Not done: a coordinator-independent registration heartbeat written by the agent itself (needs an agent-side writer and record schema).

## 3. m22 and m18

- m22: `replica-catching-up` was a burst (queue 39 events, then 0 at 04:57Z); the replica applies it, the stage `dependencies` then ran (3/6). The rule blocks on any queue above 0 (`readyReplicaBacklogV1`, deliberate, tested), and the wait sleeps `memoryPollMilliseconds` (60 s) per turn; both left unchanged, no fault of m22 itself.
- m18: the text of round 3 (older grant format) is gone. Now stage `native`, attempt 404, waits on `repository:command remains active on native-storage:[...] (exclusive, 660+ s)`: another command on that machine holds the exclusive native-storage claim; an earlier attempt failed with the commitment-target leftover `/Users/ueli/.l/3f08/x/p` held by a live process. Needs the holder to end on m18 (no SSH here); not changed.

## 4. Other blockers seen

m02, m13, m15: `repo-mcp` fails to compile `semio-framework-value-native-decoding-loan` and `semio-framework-repo-cli` (peers' in-flight Rust edits); a heal build has the same risk. m01, m04, m05, m09: no live readiness loop; m19 retired.

## 5. Delivery and verification
See the end of this file (appended after the roll).
