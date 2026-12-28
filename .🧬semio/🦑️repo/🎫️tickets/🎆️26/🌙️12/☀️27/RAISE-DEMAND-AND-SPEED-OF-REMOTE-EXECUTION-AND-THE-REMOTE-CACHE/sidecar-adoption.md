# 🧷️ Do the scheduler and the cache outlive a restart of the replica daemon?

Read from the code and the logs of 27 December 2026 (local time). Nothing was changed or restarted.

**Answer:** they outlive the daemon's death, but not the start of the next daemon. That one ends them and starts new ones, every time.

## Cause

- `build-agent`, `build-scheduler` and `build-cache` are `outlives: true` in `🗺️topology/🔣️.json`, run in their own process groups and hold a lease of 2 h. Stop and restart of the daemon spare them.
- The next daemon adopts a launcher only if its record is at most 15 s old **and** `entrySha256` matches.
- The launcher (`🔁️replica/🧷️sidecars/🟦️.ts`, `sidecarEntryHashV1`) writes the hash over the entry **and everything it imports**.
- The native daemon (`🔁️replica/🧷️sidecars/🦀️.rs:91`, `entry_hash`) hashes **only the entry file**.
- The two can never be equal, so `claim_verdict` always says `retire` for a living launcher: SIGTERM, then a new start.

| Value on the hub, 06:40 | sha256 |
|---|---|
| record of scheduler and cache | `bc553015…` |
| entry file (what Rust computes; unchanged since 25 December) | `8b6c4791…` |
| entry with imports (what TypeScript computes now) | `dc33a64d…` |

The third differs from the first because imported files changed since 05:32. Equal rules alone would therefore still end the services after each such landing.

## Seen on 27 December

| Time | Event |
|---|---|
| 05:28:27 | daemon ended with 137 ("the watchdog of the daemon fell silent") |
| 05:31:23 | the old scheduler still writes its summary |
| 05:32:16 | first round of the new daemon; new launchers of scheduler and cache start |
| 05:32:22 | the new scheduler has restored its journal |

The daemon end at 04:38:54 was also followed by a new scheduler (04:41:11).

## Why the tests are green

The Rust test writes the record with its own `entry_hash`, the shared vectors only carry a ready `entryMatches`. No vector covers the hash itself.

## Proposal (not built)

For children with `outlives`, adopt every launcher whose record is fresh, without comparing code. The launcher watches its code itself and hands over to a successor without a gap, so the comparison in the daemon is a second, coarser rule for the same thing. The launcher also replaces itself (`handOverLauncher`, `🛰️sidecar/🟦️.ts:354`) when the hash over entry and imports has changed; but it does so only after its child ended without a crash. After a gapless handover to a successor the launcher keeps running its old code, so a change to the launcher itself would wait until the next child end. The change should close that too. Test: one vector with a record written by TypeScript and read by Rust.

It is a change to the daemon's binary, so it takes effect only after the next installation, and that installation still ends the services once.

## State, 09:40

Built as source, not compiled: `native-measure-and-adopt-stage` (Rust and TypeScript twin adopt a fresh launcher of a child that `outlives`, whatever its hash).

**A second change must land before the binary with it:** today the wrong comparison is what replaces a launcher's own code, at every daemon restart. The launcher compares its hash only after its child ended without a crash, and the three roles that hand over (agent, cache, scheduler) never end that way. Without a change in `🛰️sidecar/🟦️.ts` a fix to the launcher would stay without effect for as long as the machine runs. Wanted: when the launcher's code has changed, it starts a new launcher whose child comes up as successor, and ends itself once that child listens. TypeScript only, own stage.

**09:48:** `launcher-self-handover-stage` is written (8 tests of its own passed with fake children; type check, Rust and the older launcher tests not run). It lands before the daemon that adopts. The daemon announces its ability in the lease file it renews every five seconds, so an adopted launcher learns it too; being changed from an environment variable, which adopted launchers would never have seen.
