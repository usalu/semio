# 🗣️ An early word for a person whose call is out of reach (design, 31 December 2026)

Reading and design only. Code after the counts stage is through its tests and the coordinator says so.

## Four answers, from the code

**1. What the caller sees today.** A wait line, from the first turns on, in English or German: `[capacity] waiting {s}s for {operation}: {reason} (need … MB; … MB spare = … available - floor - …)`, with who is ahead. The gate looks every 5 s; it writes a full line when the reason or the blockers change, and every 60 s a short `nothing changed since the last line`. **When the least need is above `reachableMegabytes`, the full line already ends** `; the request exceeds the … MB this host can provide now (even after every run of ours ended): other programs hold the rest, close them or lower --memory …`. It names no program and no other machine.
`stage:catalog` asks through `withRootCommandCapacityV1` (priority `interactive` by default) and writes to standard error. The stage runner forwards the child's standard error and removes only the `admission-wait` bookkeeping records, so the lines reach the terminal of whoever started the playground. How `repo dashboard` shows them I did not check.

**The g1-m15 case:** 199 MB *grantable* is not 1,792 MB *out of reach*. The question is `reachableMegabytes` (what could come free), which I do not have for that wait. If it was 1,792 or more, neither today's sentence nor the new line applies.

**2. After one minute without a new measurement: yes.** The refusal (`hostOutOfReachV1`) already keeps, per turn, since when the call has been out of reach and the most that could have been given. The line is due when that time reaches 60 s. A large booking of ours that is about to end cannot make it false: `reachableMegabytes` already counts every run of ours as ended. It can change when other programs shrink or a service ends, so the line says `at present` and that the wait goes on.

**3. Where there is room: yes, the same function,** `hostRoomElsewhereV1` (published `waiters.json`, at most five minutes old).

**4. Footprint of programs the guard does not own: only partly.** The guard replaces the resident size by the footprint for every process it may read (`chargeWardenRowsV1`, `proc_pid_rusage`), and `others` is built from those rows; the type's text still says resident. For a process of another user the call fails and the resident size stays. Tried on the hub: `fseventsd` (root) reads `null`, its resident size is kept. No more rights are wanted, so the line says **at least**.

## Design

- **New folder** `🌡️host-capacity/🗣️early-word/`: a pure rule `earlyWordDueV1(seen, priority, operation, said)`, its wait (60 s, in its own schema), its words (language catalog), tests.
- **Gate:** next to the refusal's own lines, when due: load the module late inside a `try`, write one line, remember in the process that it was said.
- **Who:** the request's own priority `interactive` or `top`; never `batch`, `background`, `tooling`; never `interactive-service`; the same exemptions as the refusal. Root commands are `interactive` by default, so agents' calls get the line too.
- **Line:** `{operation} still waits: it needs {minimum} MB, and at present this machine could give at most {possible} MB even if every run of ours ended.` + `Large programs hold at least: {holders}.` + `{machine} has {room} MB free now.` + `The wait goes on.` The last two sentences but one are left out when nothing is known. German alongside.
- **No change** of the decision, of the capacity schema or of any published record.

## Steps

| Step | Files | With only the other half | By meaning |
|---|---|---|---|
| 1 | the new folder | old gate never loads it | nothing is said |
| 2 | `🎫️gate/🟦️.ts` | without the module the `try` ends quietly | waits and refuses as before |

It stands on the gate of the refusal and of the counts, so it lands after both, and its rollback leads back to their texts.

## Tests to write

Language-neutral cases with an independent reading: the line comes after 60 s and once; not at 59 s; not again after a minute more; not for `batch`, `background`, `tooling` or a service; not for a call within reach, however long it waits; a reading with room in between starts the minute anew, but never brings a second line; a call that gets room afterwards starts normally; both languages; no holders and no machine leave their sentences out; a missing or throwing module changes nothing.
