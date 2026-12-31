# 🎬️ `capacity run` starts what it is asked to start (stage, 31 December 2026)

Stage `capacity-run-starts-what-it-is-asked-stage`, stage-reach clean, dropped names 0. For the main session.

## Equal calls run one after another

1. **Nobody joins, and equal calls do not run side by side.** The scheduler puts identical command lines of a workspace in one serial lane. At the repo root live does this already, because there no two calls share a fingerprint. Where calls joined before (small folders), the command now runs twice, one after the other: **for a costly command that is time lost.**
2. **Behind a command that never ends** (a server, a watcher) an equal call waits as long as that one lives, also for `--operation interactive-service`. Live does the same at the root today. The waiting person reads `Queued in the scheduler at position 1` (`Wartet in der Warteschlange des Planers auf Position 1`), once per change of position. **It does not name the run in front.** Wish, not built: name it (command and since when).
3. **Side by side is not chosen,** because what else hangs on the lane is unknown.

Cancelling the running call starts the next, which ends with its own exit code; cancelling a waiting call ends it without starting its command (`asked.test.ts`).

## Lands in two steps (changed after the refusal's landing of 02:29)

| Step | File | With the other half not yet there | By meaning |
|---|---|---|---|
| 1 | `🧭️invocation/🗓️schedule/🟦️.ts`: **adds** `runCommandInvocationV1`, changes nothing else | old `⌨️command` runs as today | nothing calls the new name yet |
| 2 | `🌡️host-capacity/⌨️command/🟦️.ts` uses it | needs step 1 everywhere | a machine at step 2 joins nothing; one at step 1 still joins: each is consistent in itself |

`bounded.py`'s variable is read by the old command and ignored by the new one: no order needed.

**Later small stage (step 3):** `runSingleFlightCommandV1`'s `capacity run` leftovers, `commandFingerprintV1`, its Python oracle, `fingerprint-admission.*` and the identity test's use of the old name. They stay until step 2 is on every machine.

## The two deleted files go with step 2, not later

`🗓️scheduler/🧪️tests/🛫️single-flight/private-run.test.ts` and its cases `private-run.json` test that `SEMIO_CAPACITY_RUN_PRIVATE=on` keeps a run from being shared. Step 2 removes that variable and its export `PRIVATE_CAPACITY_RUN_V1`, which the test imports, so from then on it cannot even load. What it protected (a run of one's own) now holds for every run, and `asked.test.ts` shows it: two equal calls each run their command, each books for itself, no fingerprint.

## What goes (steps 1 and 2)

- Joining in `capacity run`, the fingerprint of its folder as this command books it, and the memory for that step.
- `SEMIO_CAPACITY_RUN_PRIVATE` with `private-run.*`. `SEMIO_CAPACITY_RUN_JOINABLE` never landed.

## What stays, and why

The four `fingerprint*` policy rows of the scheduler schema: the native program and Cargo planning read them, and the schema is a contract file.

## One edit outside the stage (ticket file, for its owner)

`☀️27/FAST-LANDINGS-AND-TESTS/bounded.py`, line 106: remove `,SEMIO_CAPACITY_RUN_PRIVATE='on'`, so the call ends `SEMIO_REPO_SELF_REINSTALL='off')`. Harmless either way after the landing: the variable is read by nothing.

## Text for native-release-list.md

> **`capacity run` joins no run (lean-builds, 31 December).** TypeScript starts what it is asked to start (stage `capacity-run-starts-what-it-is-asked-stage`). The installed program still joins equal calls and still fingerprints the folder (`🌡️host-capacity/⌨️command/🏃️run/fingerprint.rs`, `schedule.rs`, `🧭️invocation/🗓️schedule/🔑️identity/directory.rs`). Remove both there, with the four `fingerprint*` policy rows if nothing else reads them. Not written, not compiled.

## Timings (31 December, 01:50 to 02:05)

`repo capacity run --memory=64 -- bun --version` in a safe scratch checkout of the hub (`capacity-run-trial-2128`, live readable to nobody there), `nice -n 19`, a fresh implementation store and one untimed call on each side:

| Text | 1 | 2 | 3 | load | grant for "fingerprint of the inputs" |
|---|---|---|---|---|---|
| live's two files | 14.7 s | 16.6 s | 10.9 s | 62 to 67 | yes |
| the stage's two files | 9.9 s | 11.9 s | 5.4 s | 57 to 58 | no |

The load was lower for the stage's runs, so the gain is not measured cleanly; that the fingerprint step is gone is. Before, on live itself at 23:07 on 30 December: 12.5, 23.3 and 14.3 s at load 42 to 45. The first call after a text change promotes a new sealed snapshot (244 and 410 s here) and is not counted.

## Tests

Queued in the light line; see the report.
