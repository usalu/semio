# Result SEA (12/11 ~23:32): install runs an implementation sealed from the current live tree

## Cause
Policy `promotion.rule = explicit` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔣️.json`): every command runs the promoted snapshot; a drifted tree is only announced, promoted in the background, or promoted once quiet 2 min / snapshot 4 h old. Two more leaks for a flight: (a) the check record (`noticeMilliseconds` 5 min) skips the drift probe; (b) `resolveSealedImplementationV1` joins a live promotion (`satisfied` -> status busy, "promotion-in-flight, does not wait") and its `served()` accepted any moved pointer, fresh or not. Hence flights 46/47/53/IN6 ran older code. There is no native twin of the selection (Rust `📊️status`, fleet-status and scheduler only read/display the policy JSON, which stays compatible).

## Done
- Policy `promotion.current` (rows of leading words): `run repo-mcp:install`, `run repo:install`; schema + 3 bilingual texts (`current`, `currentRefused`, `currentCancelled`).
- `🟦️.ts`: `sealedCurrentCommandV1` (matches after leading words/options); `sealedExplicitActionV1` gets `current`: urgent, ignores the check record, promotes any drifted tree even a known-blocked one (so the block is reported and the command refuses).
- `📤️promotion`: `SealedDepsV1.current`: never joins (`satisfied` false), waits for the lock (existing `waiting` progress notices), `served()` and the post-wait "served" require freshness against the live tree, so a peer's older promotion is re-promoted.
- `🔁️promoter` passes `current`; `🚦️trampoline`: current commands pass a demand `{current, signal}` to every promotion (door + kernels), never start the background promotion, SIGINT/SIGTERM abort (exit 130, second signal exits at once), any failed/blocked/busy promotion refuses with exit 75 and the blocked rows instead of running the older snapshot.
- README (en/de) documents the rule. Test hardening: trampoline real-process helper now scrubs inherited `SEMIO_SEALED_PARTITION_*`/`SEMIO_SEALED_DOOR_DIGEST` (11 tests failed with "Strict inherited partition admission" whenever run under the pinned door).

## Verified-by
`SEMIO_SOURCE_SNAPSHOT_MODE=off repo test-file`: single-flight 5 pass (2 new: current awaits a 700 ms real lock holder then promotes B, status promoted, no "does not wait"; lock bound -> busy never served, abort rejects), store 24 pass (new: matcher + action law incl. blocked/unchanged), trampoline 17 pass (2 new: demand + exit 75, SIGINT -> 130 with one promote call), policy, refusal-text, native-bypass, closure (3 pass, door within headroom).

## Not done
- Not run end to end through a real install flight (IN6 flying; per brief). Operators no longer need `SEMIO_REPO_SEAL=promote repo tools list` before `repo run repo-mcp:install`; other verbs still follow explicit (extend `promotion.current`).

## INSTALL REQUEST (SEA)
None: bun/TS door; takes effect when the next promotion seals it (`SEMIO_REPO_SEAL=promote repo tools list` once, by the INSTALL lane, before the next flight).
