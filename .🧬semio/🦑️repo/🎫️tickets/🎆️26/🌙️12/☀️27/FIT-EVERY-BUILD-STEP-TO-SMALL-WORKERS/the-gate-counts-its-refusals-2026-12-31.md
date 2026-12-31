# 🧮️ The gate counts its refusals (stage, 31 December 2026)

Stage `the-gate-counts-its-refusals-stage`, stage-reach clean. For the main session.

## Where the record goes: its own file

`waiters.json` has a closed schema (`additionalProperties: false`) that `🚢️fleet-status/🖥️hosts` checks, so a machine with the older text would reject a longer record. It is `refusals.json`, published beside it by the ready role. No native program reads `waiters.json`, and none reads the new file.

`{version, origin, atMs, sinceMs, hours:[{hourMs, counts:{kind: n}}], last:[20 rows]}`, 48 hours. A row: `atMs, operation, kind, wantedMegabytes, leastMegabytes, possibleMegabytes, waitedSeconds`. No command, path, label or session.

## How it counts

Each refusal appends one line to the file of its hour in the ledger directory: no lock, so processes refusing together lose none. A write that fails changes nothing.

The append has no time bound of its own. It writes to the directory where the gate has just written its own queue row and grants with the same synchronous calls: a disk that hangs stops the gate there first. Only a refusal loads the module; an admitted call and any other error load nothing.

## What is counted

Every `HostCapacityRefusedV1` that leaves `withHostCapacityV1`, whatever its kind, plus `queueFull`, the two growth refusals at their source and `nestedExceedsGrant`. Not `abandoned` (the caller left). `notAdmittedAtOnce` is counted: it is a kind, but a call that asked to be admitted at once may simply try later.

**Not counted:** the installed native programs' own refusals; the argument checks of `⌨️command` (`cargoGrantBelowFloor`, `exactGrantRequired`); a refusal a long process catches before it leaves the gate, other than the ones above.

## Lands in two steps

1. New files: `🧮️refusal-count/` (module, schema, oracle, tests).
2. `gate`, `upgrade`, `🌡️host-capacity/🟦️.ts`, `ready`.

**The module is never imported statically by a changed file.** Each counting place loads it late inside a `try` (the ready role at its first refresh), so a machine without it refuses and admits as before. `queueFull` only carries a property and imports nothing.

| Pair, one half missing | By meaning |
|---|---|
| new gate, no module | refuses as before, counts nothing |
| module, old gate | nothing is written |
| new gate, old ready | counted locally, not published |
| new ready, no module | publishes everything else; the refusal refresh fails quietly |
| new upgrade or library, old gate | only their own refusals are counted: the numbers are low, `sinceMs` does not show that |

## Order of landing and rollback

This stage stands on two that are not on live (31 December, after the rollback of 02:29):

| File of this stage | Based on the text of | Base sum |
|---|---|---|
| `🎫️gate/🟦️.ts` | `a-call-that-cannot-be-served-is-told-so-stage` (needs its `⛓️hold-and-wait` and words first) | `c4f5311bbc…` |
| `🚦️ready/🟦️.ts` | `a-repair-does-not-wait-for-every-file-stage` | `d5804b4fc0…` |

- It lands after both.
- **Its rollback leads back to those two texts, never to today's live.** A rollback taken from today's live would take both earlier stages out.
- If either stage changes before it lands, this one is rebased and gets a new sum.
- Its tests are run on a copy of all three (`…-stacked-CHECK-ONLY-stage`, never landed).

## Text for native-release-list.md

> **Count refusals (lean-builds, 31 December).** The TypeScript gate appends one line per refusal to `<ledger>/refusals/<hour>.jsonl` and publishes `refusals.json` (`🧮️refusal-count/🔣️.json`). The installed program's refusals are missing from it: append the same lines where the native gate returns `Refused` or `Unreachable`. Not written, not compiled.
