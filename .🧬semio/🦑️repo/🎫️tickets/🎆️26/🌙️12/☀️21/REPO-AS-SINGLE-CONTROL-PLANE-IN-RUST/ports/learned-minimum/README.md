# 🎓️ A run never starts with less than it measurably needs

Three patches, TypeScript and Rust, in this order: `1-learned-minimum.patch` (24 files), `2-a-waiting-job-lets-go.patch` (17 files) and `3-others-hold-is-a-wait.patch` (35 files). If `coded-message-tests` 1 to 10 are not live yet, apply them first. `capacity-charge-line` changes the same line of a type: apply it after these three, in the version `capacity-charge-line.after-learned-minimum.patch` in this folder. **Nothing was run or compiled**, only the three Python oracles. A running service keeps the old code until it reloads.

## What was wrong

A run could start with the least its operation declares (2304 MB), even when its class had measured far more. In the simulation `memory-fit`, seed 5, two runs of 5970 and 5877 MB start side by side and exceed the memory of the machine by 316 MB.

There were two more holes in the gate. When other programs hold the memory for three minutes, or when a request waits alone, the gate shrinks it to whatever is free. A raised minimum alone would have been bypassed there.

## The rule

| Condition | How | Law |
|---|---|---|
| 1. Smallest useful form | Every measured run is scaled to the form with the fewest jobs, never above its measured peak. The gate still tries fewer jobs before it waits. | table `needs`; "fewer jobs come before waiting" |
| 2. Only measured peaks | At least three fresh runs of the same class (half-life three days), without one lone outlier. A cut run raises the need by what it held plus 25 %, and never lowers it. | table `needs` |
| 3. Upper bound | A need above the largest booking of one request (9012 MB here) takes that whole booking. A need above all memory over the floor (13108 MB here) is refused at once, with the need and the most the machine gives. | table `starts`; "a need above everything" |
| 4. Waiting | Memory that others hold is a wait, never a refusal. The line names need, free memory and who holds most, in both languages. It appears at once, again when something changes, and as a short line every 60 s. It can be cancelled and keeps its place. Only a bound that the caller passes ends it, and the refusal names that bound. | gate laws: a hundred rounds, bound, cancel; Rust: six hours of rounds; "a large run is not starved" |
| 5. One decision | `🧪️tests/🎓️learned-minimum/🔣️.json`: 16 needs, 6 requests, 7 starts, answered by `🐍️.py`, read by TypeScript and Rust. | all three |

## Does a waiting run hold anything another run needs?

| What | Held while waiting? |
|---|---|
| Gate | No. Only its row in the queue. The ledger lock is taken and released in every round. |
| Grant of an enclosing command | Lent to others by the existing rule after five seconds. |
| Scheduler slot, booked megabytes, shared compiler lane | **Yes, until now.** The job counted as running while it waited in the gate. Patch 2 changes that. |
| Lane of its own identity | Yes, on purpose. Otherwise the same run could run twice at once. |
| Small starting grant of a run that wants to grow | Yes. The run is already working and needs it. |

Patch 2: the job reports the wait as its progress. The scheduler then does not count it for slots, budget and shared lanes. At most four jobs let go at once; more could exceed the twelve waiters the gate allows one session, and the gate refuses beyond that. When the memory is granted, the job counts again, so for a short time up to four jobs more than eight can run. The gate still guards the memory.

## Patch 3: memory that others hold is a wait for everyone

| Case | Now |
|---|---|
| No measured need, behind long-running services | Waits in its place. The line names need, what can be free, and each service with what it holds. |
| Growth that services block | The run keeps what it has and the request stays open. The line appears once and again only when a service changes. |
| Fixed `--memory` | Waits. Only a bound from the caller ends the wait. |
| No measured need, other programs hold the memory | As before: after three minutes it takes what is free, if that is enough to start. New in Rust: it keeps its age in the queue. |

**The bound.** `SEMIO_CAPACITY_UNREACHABLE_BOUND_MILLISECONDS` says how long a need may be out of reach. After that the caller gets the typed refusal (`kind: "unreachable"`, now with `boundMilliseconds`). Behind services it is refused after 30 minutes, as today. The variable is not passed on to the command that runs.

**The two readers.** The graph reader and the replica build each pass their own policy value `capacityBoundMilliseconds`, three minutes. One law on each side runs a fake command and checks that the bound arrives. The replica file belongs to sync-ready. Agreed with that session: this patch goes live first, then its series passes the same bound in its rewritten `build`. Until then these stay as they are: the key `capacityBoundMilliseconds` in `definitions.Publication.const` of the native schema, that schema line, and the variable `SEMIO_CAPACITY_UNREACHABLE_BOUND_MILLISECONDS`. Tell sync-ready before changing one of them.

**Asking a service for memory: not built, on purpose.** The path exists (`<id>.serve`), and the graph service and the MCP server already use it by themselves as soon as nothing runs. If a waiting run wrote that marker, the service would not know. It would still believe it holds its full booking and would run its next build without one. So the line only says which services "only serve" and have already given memory back.

This showed a small fault that is repaired here: such a service was still counted with its full booking when the gate worked out what can be free.

**A cancelled waiting job** (patch 2): law in both languages. Its booking is free while it waits, stays free after the cancel, ends once, and a late report changes nothing.

Still refused, because waiting can never help: a need above what the machine can give, two runs that wait for each other, a run that waits for its own parent. A graph plan whose growth exceeds what the machine can reach (`growthExceedsHost`) also stays a refusal, because the slice pool answers it by cutting the work smaller. Its text no longer says "ever"; when other programs hold part of the memory, it says so, names who holds most and what would be possible without them. Key and numbers are unchanged.

## Two decisions of mine

- **No safety margin in the minimum.** The margin of 25 % stays in what a run asks for. With the margin, the runs of the simulation would need 7346 MB, but 7108 MB is the most that is ever free there, so they would never start. Without it they need 5877 MB and run one after the other: 47 to 131 minutes for eight runs, horizon four hours (computed from the recorded times, not simulated).
- **No real "alone" mode.** Between 9012 and 13108 MB a run takes the whole booking, but a small run may still start beside it. Recorded peaks are capped at half of the assignable memory (6554 MB here), so no class of this Mac gets there unless it has its own ceiling; that is only the course build.

Not covered on purpose: cargo builds, because their compiler units take their own grants; graph plans and slices, which have their own rules; the class `command`, which mixes unrelated commands.

## What changes on this Mac

Read from `estimates.json` on 23 December, read only. The store keeps at most 16 runs per class, so the counts are lower bounds. Classes with a rule of their own (cargo, slices, commands) are left out.

- 58 recorded runs of the last seven days are in classes this rule judges. **16 of them, all `run repo-mcp:install`, get a higher minimum: 2632 instead of 2304 MB.** They wait longer only while between 2304 and 2632 MB are free. How often that happens is not recorded.
- No other class changes today. `dependencies sync` needs 1538 MB, below its declared 2304 MB.
- Close to it: `test-file repo-case` would need 2819 instead of 512 MB once it has a little more fresh evidence (2.7 of 3 runs; 4 runs a week). The small typecheck would need about 6000 MB (1.2 of 3 runs; 4 runs a week). **That one would be felt:** it would rarely run beside anything else.
- No cut run is recorded, so condition 2 raises nothing today.

## Also in the patch

- Rust forecast: a cut run could lower the learned share of a cargo class. TypeScript already left such runs out unless they raise it; now both do. Law over the shared `bounds`.
- `memory-fit`: the training runs carry their measured peak, the simulated request uses the new minimum, and the "previous" policy no longer has the run slots, which made laws 2 and 3 outdated.

## To run after the install

Compile: `semio-framework-capacity-estimates`, `semio-framework-capacity-run-request`, `semio-framework-capacity-run-admission`, `repo-cli`; the request schema changed, so every crate that embeds it is rebuilt.

For patch 2 also `semio-framework-repo-scheduler-*`.

Tests: `🧪️tests/🎓️learned-minimum`, `🕰️unreachable-clock`, `⏲️service-held`, `🧾️grant-record`, `👥️upgrade-agents`, `🧾️blockers`, `📖️catalogue`, sidecar `🕸️graph/🔭️read`, `🙋️wanted/🎯️reach-ask`, replica `🔄️native`, scheduler `🧪️tests` with `🚏️capacity-wait`, `📈️memory-fit`, `📐️estimates`, `📐️scaling`, `🚉️gate-need`, `🛟️unsatisfiable`, `🛟️capacity-starvation`, `⛓️hold-and-wait`, `🍽️starved-minimum`, `🎰️run-slots`, `🪜️phases`, `🛰️planned-grant`, `🔼️upgrade`, `🔬️test-file`, type check. The large-run law uses a simulation I could not try; if it is red, look at its bound first.

Undo: remove the patches in reverse order; no stored data changes.
