# Replica Stall Watchdog (blocker g1-server-207)

## Problem

A worker replica could keep its process alive but make no progress for hours (g1-m02 164 min, g1-m10 and g1-m20 after about 00:51 and 01:42 UTC), so code fixes never reached it. The coordinator healed it by hand with `repo fleet mesh call <origin> restart-replica`.

## Where it lives

The component that supervises the replica on each worker is the boot stage (`🔁️replica/🛟️supervisor/🟦️.ts`, the stable entry the service manager runs). It spawns the daemon as its child, already watches its beat (completed turns, event-loop lag) and takes directed restarts from the store. It had no judgment on the activity record. The daemon writes `activity.json` (schema `Activity`, `🩺️attest`) from two places: an early thread and the fleet thread (`🏃️daemon/🛡️fleet`), so `wallMs` keeps advancing while the main loop can hang.

## Writer semantics (what "idle" and "stalled" mean)

Read from `🏃️daemon/🦀️.rs` (`Phase`):

- `progressMs` is the wall time at which `done` last changed. `done` = `peak - left` of the publish queue, `total` = `peak`.
- `stage` is the lap the main loop is in (`LAPS`), a named step inside it, `pause` (the sleep between turns) or `sync-paused` / `store-down` (outside causes), at the instant the record is written. Because the fleet thread writes the record, an idle replica shows varying laps.
- `sinceMs` is when the current lap or step was entered.
- Live data of the fleet (21 origins) showed idle replicas in `pause` with `done == total`, and catch-up of a 440k path backlog standing 26 min between two changes of `done` (g1-m13, g1-m06, g1-m17). So `progressMs` alone cannot be the criterion, and the bound must be far above 26 min.

## Decision rule (`activityVerdictV1`, schema `Policy` / `Verdict`)

In this order:

1. `invalid`: not a closed record (missing, negative, fractional or text counts).
2. `foreign`: `startedMs` before the spawn of the watched daemon (record of an earlier daemon).
3. `stale`: older than `freshMs` (5 min); a dead writer is judged by the older beat watchdogs.
4. `paused`: stage `sync-paused` or `store-down` (outside cause), never restarted.
5. Paths queued (`done < total`): `stalled` when `wallMs - progressMs >= stallMs` (60 min), else `ok`. This includes the pause with a queue left.
6. Nothing queued and stage `pause`: `idle`, never restarted, however old `progressMs` is.
7. Nothing queued in any other lap: `stalled` only when that lap stood still for `stallMs` (`wallMs - sinceMs`).

`stallMs` 0 (env `SEMIO_FLEET_BOOT_ACTIVITY_STALL_MS=0`) turns the watchdog off.

## Action

- The stage polls every `pollMs` (30 s), asynchronously and bounded by `storeMs`, while the daemon is ready.
- On `stalled` and an allowed rate limit it records the time in `.cache/f/boot/activity-restarts.json`, says a bilingual notice, files the blocker and stops the daemon child (SIGTERM, `graceMs`, then SIGKILL, the same stop as a directed restart). The stage then starts the same candidate again inside its own process (`candidate` loops on a new `respawn` outcome).
- Rate limit (`activityRestartVerdictV1`): at most `maximumPerWindow` 3 restarts per `windowMs` 24 h (`budget`) and `cooldownMs` 60 min between two (`cooldown`). Refused restarts are only reported.
- Blocker through the blockers domain (loaded lazily, as in the readiness reporter): agent `fleet-replica-watchdog`, category `replica`, scope `fleet`, area `fleet replica stall`, evidence `v1/origins/<origin>/activity.json`, bilingual suggestion. The summary has no stage, number or origin, so every worker files into one blocker. Severity `degrading` after a restart, `blocking` when the limit refused it. A failing report never fails the stage.
- The supervisor is never killed or signalled: only `proc` (the daemon child) is stopped. The gate verb `restart-replica` does `launchctl kickstart -k` (macOS), SIGTERM of the replica pid (Linux) or ends the logon task (Windows), which would also end a supervisor that ran it. The watchdog therefore performs the same stop and start of the daemon, but keeps the stage process; the manual gate verb stays available. A directed restart of the store (exit 75, service respawn) was not used for the same reason.

## Files

- `🔁️replica/🛟️supervisor/🐕️activity-watchdog/🧬️schema/🔣️.json`: policy, verdict, report texts, fixture schema.
- `.../🐕️activity-watchdog/🟦️.ts`: rules, request, watchdog, real adapter. `.../🦀️.rs`: Rust twin of the rules (module `watchdog` in `🛟️supervisor/🦀️.rs`).
- `.../🐕️activity-watchdog/🧪️tests/🧫️fixtures/🔣️.json`: 29 verdict cases, 11 restart cases, 6 limit cases, 2 report cases. `🧪️tests/🟦️.ts` (rules, schema, blocker request, end-to-end watchdog on a real store folder with the real Blockers store) and `🧪️tests/🐍️.py` (independent oracle sharing no code).
- `🛟️supervisor/🟦️.ts`: `candidate` loops on `respawn`; `candidateOnce` loads the watchdog by dynamic import (missing or broken module means no watchdog) and polls it.
- `🛟️supervisor/🧪️tests/🦀️.rs`: plays the same fixture against the Rust twin.

## Tests

`SEMIO_LANGUAGE=en repo test-file <file>`: the new `🧪️tests/🟦️.ts` passes (10 tests, Python oracle agrees). See the chat summary for the supervisor regression files.

## Limits and follow-ups

- The bound (60 min) is deliberately conservative; the stalls to heal stood 164 min. It can be lowered in the schema once the long catch-ups of a cold start are measured.
- A record that goes stale because the fleet thread cannot write to the share is not judged here.
- The workers pick the rules up with the next code generation; until then restart by hand with the gate verb.

## Verification

- New watchdog tests: 10 pass. Existing supervisor tests (`🧪️tests/🟦️.ts`, `🛰️directed.ts`): 7 and 4 pass after the supervisor edit.
- The Rust twin (`🦀️.rs`, test in `🧪️tests/🦀️.rs`) was written but not compiled or run here.
