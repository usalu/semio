# 🧭️ A call that cannot be served is told so (stage, 30 December 2026)

Stage `a-call-that-cannot-be-served-is-told-so-stage`, 7 files, stage-reach clean (the words are in `⛓️hold-and-wait/📖️texts/🔣️.json`, checked by the language-catalog schema; the capacity schema is untouched). For the main session. TypeScript only; test state is in the report.

## Cause, checked

The decision refuses (`starved`) only when `infeasible`: the least need is above cap less interactive reserve, i.e. what the whole machine may ever give. The place in the line uses `drainedRoom`/`drainedBudget` (persistent operations taken off), published as `reachableMegabytes`. A need between the two waits for ever.

## Rule now

The gate (not the decision) follows each ordinary waiting call: when its smallest need (fewest jobs, reduced-start floor if lower) is above `reachableMegabytes` in every reading for `wait.starvedMilliseconds`, it ends with the refusal kind `memoryUnreachable` and its own words (wanted, smallest, most that could be given, fewer jobs, a machine with the room if a fresh published `waiters.json` shows one). One reading with the room, or a break longer than `unreachableYieldMilliseconds` between readings, starts the time anew. Left alone: quiet, elastic, prerequisite, upgrade, interactive-service, holders, growth.

- Kept in the waiting process's memory only. A restarted caller starts its thirty minutes again.
- The thirty minutes run from this process's first reading, never from the arrival: a request may carry `queuedSinceMs` up to three hours back (a tool renewal) and is not refused at its first look (test `arrived two hours ago`).
- The older path for calls above `hostPossibleMegabytesV1` (scale the memory down after 3 minutes) is unchanged and runs first.
- A call whose fewest jobs fit is never refused; it starts with those when the room is free (test `fewer jobs fit`).
- **Why nothing is offered in m18's case:** both `cargo` calls state least = wanted (8,930 and 9,697 MB), so there are no fewer jobs to offer. The room is short only by what services hold, and no scaled-down memory is offered.
- Behind it nothing is held back: a refused waiter leaves the line.

## Who it does not reach

- **Calls already waiting:** a process runs the text it loaded when it started.
- **Installed native `repo` programs.** m18's head holds 11 MB in one program, which looks native (inferred, not seen).
- m02, m08 and m12 hold their own `📏️decision/🟦️.ts` (told by lean-builds; this stage does not touch that file).

## The seven `queue-order` calls on m18

No older program is needed. The present text says `queue-order` for all seven when the head has a reduced-start floor (`floorMegabytes`) a little above the free room (replay of m18's records, head waited 9,820 s: floor 1,500 with 1,000 MB free, 2,304 with 1,782, 3,000 with 2,335). The text before far head says the same. The published records carry no floor, so the earlier replay could not show it, and m18's head's real floor is not known. Its published reason at 23:31 is `shrunk`: by the publisher's own reading it could start reduced, and it has not, so the waiting process decides otherwise than the publisher.

## Text for native-release-list.md

> **A call that cannot be served (lean-builds, 30 December).** The native gate (`🎫️gate/🚪️selection/🦀️.rs`) already judges by the persistent-aware `reachableMegabytes`, but refuses a call it cannot reshape after `wait.unreachableMilliseconds` (3 minutes) of its own and keeps no memory of a reading with room. TypeScript (stage `a-call-that-cannot-be-served-is-told-so-stage`) refuses only after `wait.starvedMilliseconds` without any reading with room, and names the most that could be given and a machine with the room (`memoryOutOfReach`, `memoryOutOfReachElsewhere`). To port: the same window and the two messages in `selection/🦀️.rs` and `notice.rs`. Not written, not compiled.

### What a published record would have to carry to show this next time

- In each row of `waiters.json`: `floorMegabytes`, the reduced-start floor where the request has one.
- Who says `reason`: the publisher's own reading, not the waiting process. A second field with the reason the waiting process last gave itself, and when.
- Per row, the text the process runs (its digest or start time) and whether it is the installed program or TypeScript.
No change for it now.

## Assumed in the m18 test table

The records carry no total (16,384 MB assumed), floor (2,457), cores, pressure, swap, load, jobs per call or reduced-start floor. Free memory is taken as the published grantable amount plus the floor. Grants beyond the eight listed count as holding nothing.

## Does the gate's contract change? (asked by the main session)

**No. Only the words are new.** Checked by reading:

- **Kind:** the refusal is `memoryUnreachable`, a name the schema and the native gate already have (`notice.rs`). It is not `starved`, which is a decision's wait reason in both gates. No new error name, no new wait reason, nothing new in the published records (a refused call leaves the line).
- **Exit code:** 1, as for every refusal not listed in `retryableRefusals`. No native program reads the words of a TypeScript caller.
- **Who acts on a refusal by name:** the resident slice pool (`👷️slice-pool/🟨️.mjs`) takes `memoryUnreachable` and reads `values.capacity`. Neither the existing refusal of this name nor the new one carries it, so it offers nothing in both cases.
- **Values:** the new one carries `operation`, `wanted`, `minimum`, `possible`, `seconds` (and `machine`, `room`), not `floor`, `total`, `foreign`, `needed`. I found no reader of those four.
- **One thing that is not new but now matters more:** only the native gate writes `SEMIO_CAPACITY_REFUSAL_FILE`. A graph read whose `capacity run` went through the TypeScript gate and was refused after 30 minutes sees a plain failure and backs off; it does not learn the grantable amount. The older TypeScript refusal writes no file either.

## `💤️idle-grant` under the light runner: can the new text reach it? (31 December)

**By reading, no.** The red case, "the holder writes the clocks of a low grant beside its row…", holds **one** grant and has **no waiting request beside it** (the file's other case, "an idle holder releases lane memory", does have a waiter; it did not go red).

- **Path:** `withHostCapacityV1` asks 4,000 MB with 20,000 available and is admitted at its first turn. The new lines run in that turn before the admission: `hostOutOfReachExemptV1`, `hostLeastMegabytesV1` and, because the verdict is `admit`, `outOfReach = undefined`. All three are pure.
- **When a grant is written or removed:** no line of those paths differs from live. The whole difference of `🎫️gate/🟦️.ts` is the import, one variable and the block in the waiting loop.
- **How long a look at the ledger takes:** no further file is read or written per turn, and no record is kept on disk. `hostRoomElsewhereV1` reads files only on the way to a refusal. At load time the module binds one small text catalog.
- **The error:** `ENOENT` on `grants/<id>.json`, 1.4 s after admission, at the first read of the row (line 100). What removed the row is not explained.
