# Queued drivers cancelled as unadmitted (2026-12-06)

## Root cause

The front door of `repo cargo ...` and `repo test-file ...` waits for its turn in the **scheduler** (`~/Library/Caches/semio/scheduler`, "Queued in the scheduler at position N"), not in the host-capacity queue (`host-capacity/queue`) that the warden reads as `waiting`. The warden already exempted every process with a request in the host queue, a grant, or such an ancestor or descendant. A scheduler ticket was invisible to it, so a heavy `bun --eval` loader (270 to 640 MB charged) with a ticket was a heavy root without a grant: it was claimed for at the gate, flagged `refused` after 20 s, and cancelled as `unadmitted` as soon as the level reached guard (records `65442`, `65976`, `58718`, `55846`, ...).

Reproduced: `repo cargo ... -- metadata` (door pid 94058) submitted its ticket at 14:14:12, queued, and was cancelled at 14:17:14 with reason `unadmitted`, 330 MB, no entry in the host queue.

## Fix (1): a ticket is a waiting request

`🗓️scheduler/🎟️ticket/🟦️.ts` (`runScheduledV1`, the client every door uses): the process holds a warden claim (`claimHostWardenSubjectV1`, owner `scheduler-ticket`, no grant) from before the submission until its last open ticket ends (counted per process, also released when the submission is refused). The claim is refreshed on every poll, so a crashed process loses it within the claim window (10 min). The warden already lists claimed pids as waiting, so the process, its loader below a trampoline and everything below it are never `unadmitted`; admission still counts the memory (the warden charges it as foreign memory). A truly unadmitted heavy process (no ticket, no grant, no request) is still listed and ended.

Not covered: the seconds before the ticket exists (the door starts, plans, then submits; about 29 s in the repro). The claim-for-grant attempt of the warden covers that window, a cancel needs guard or danger and a `refused` flag (20 s).

## Fix (2): a lighter wait

Measured before (sealed snapshot of 2026-12-06 14:05, waiting doors):

| process | state | resident | footprint |
| --- | --- | --- | --- |
| door 94058 (`repo cargo`) | 1 s after start | 227 MB | |
| same door | 6 min waiting | 307 MB | 330 MB at cancel |
| door 40063 (`capacity run`) | 16 min waiting | 323 MB | 455 MB (444 MB of it JS heap, `footprint -p`) |
| door 74034 | 10 min waiting | 367 MB | |
| loader of a live `repo cargo` (35496) | 1.5 min waiting | 75 to 418 MB (paged) | 284 MB |
| waiting trampoline `bun script.ts` | | 25 to 30 MB | |

What it holds: about 230 MB is the captured loader, which inflates and evaluates the whole implementation before the command knows it has to wait (resident at 1 s of age); the rest (up to 450 MB footprint) is JS heap that accumulates before and during the wait. Importing the door, host-capacity and ticket modules in a fresh bun costs 47 MB, so it is the eager evaluation of the bundle plus its first-phase heap, not these modules.

Done: when a ticket first observes `queued`, the client forces one full collection (`Bun.gc(true)`) and reports resident before and after through the `timing` diagnostics (`queued-lighten`, `SEMIO_DIAGNOSTICS=timing`). Ports `collect`, `resident`, `onLight`, `claim`, `release` make it testable.

Not done and not measured after: the effect of the collection on a real door (the running doors execute the sealed snapshot, which only a landing or `SEMIO_REPO_SEAL=promote` replaces; I did not promote the shared tree). The structural fix, loading the implementation lazily after admission or splitting a light waiting door from the heavy worker, belongs to the sealed loader (`🏛️sealed`, `capturedLoaderArgumentsV1`) and is a larger change; the expected gain is the 230 MB base plus the heap.

## Tests

- Warden fixtures (Python oracle writes the expectations): `unadmitted`, 2 new cases. A loader whose trampoline holds a ticket claim, and one that holds it itself, are not listed; the loader of an identical command without any is listed; with nothing waiting all three heavy loaders are listed.
- `🗓️scheduler/🧪️tests/🪪️queued-driver/🟦️.test.ts` (2): a queued ticket holds the claim of its process, lightens exactly once, and the claim is gone after the ticket; a refused submission gives the claim back.
- Run directly with the pinned bun: queued-driver 2 pass, scheduler suite 41 pass, warden suite 82 pass, victims-and-backpressure 9 pass; `python3 -I 🐍️.py --check` ok.

## Open

- The running doors keep the old behaviour until the sealed snapshot is promoted.
- Claim files of killed processes stay until they expire (the warden ignores dead pids).

## Follow-up (2026-12-06 14:35): promotion, pre-ticket gap, light wait

### 1. Promotion
The sealed README names the promoter: the landing gate runs `SEMIO_REPO_SEAL=promote repo` after every landing that touches the tool, and the notice every command prints says the same ("They reach no command until a landing or SEMIO_REPO_SEAL=promote promotes them"). `live` is no longer an accepted mode (`Expected SEMIO_REPO_SEAL=sealed|promote, got "live"`), so an edit of the tool reaches no command by any other route. Promotion is single-flight under the store lock, boots the candidate, runs `repo leases status` and `repo capacity status` through it and keeps the old pointer on any failure, so it is a normal, repeatable operation. I ran it twice after the suites passed (`SEMIO_REPO_SEAL=promote repo`, exit 0; door snapshot `5b0f70be7d17`, then `f1bd295f9f71`). It promotes the whole live tree, so other agents' unpromoted edits went in with mine.

Verified on the new snapshot: a fresh `repo cargo ... -- metadata` door (pid 9192) shows the claim `repo-door` from age 1 s, and the ticket's claim takes over while it waits; both runs were killed and their claim files removed.

### 3. Pre-ticket gap (done)
- New light module `🛡️warden/🪪️hold/🟦️.ts`: `holdWardenClaimV1` (counted per process and directory, refreshed by an unref'd timer, removed with the last release, release idempotent) and `holdPreTicketWardenClaimV1` (ends with the door or after `preTicketHoldSeconds`, 120, new policy number).
- The front door takes it through a new port `claim` of `runBuildDoorV1`, called as soon as the route is `full` and before the source snapshot door runs (that snapshot, not the planning, was most of the 19 to 29 s before the ticket: the first live run on the new snapshot showed no claim until age 19 s, when the hold sat after the snapshot). A help request, a refusal and a light verb never take it, and the light-command law (no host-capacity module for `--help`) stays intact: the hold module is imported lazily by the door.
- The ticket client uses the same counted hold, so the door's claim and the ticket's share one file.
- Tests (`🗓️scheduler/🧪️tests/🪪️queued-driver`, 4 pass): counted holds and idempotent release; queued ticket claim, single collection, release; refused submission releases; door order (claim before snapshot for `repo run`, none for help or a light verb, release at the end).
- Uncovered: the first one or two seconds while the trampoline starts the loader and the loader decodes the snapshot (the process has no code yet), plus the trampoline itself (it may import only Node built-ins). The warden's own claim attempt (20 s) covers them.

### 2. Light wait (not done)
Measured on the new snapshot with a waiting `repo cargo` door: resident 217 MB, footprint 333 MB at 55 s; the trampoline above it 28 to 42 MB; a minimal door command (`repo capacity status`) peaks at 335 MB resident while the trampoline-only `repo service host status` peaks at 45 MB. So the weight is the loader, not the waiting: it reads the whole snapshot (51 MB JSON, hashed, split, parsed into the file table with the images admitted) before the first line of door code runs, and the door that queues is the same process that must run the command afterwards.

Why I did not change it: both options need more than a local edit and each touches the sealed same-snapshot guarantee.
- Lazy evaluation after admission does not shrink the base: the 220 MB exist before any module of the command is imported (importing the door, host-capacity, ticket and schedule modules adds 47 MB in a fresh bun).
- A light waiting client has to submit the ticket before the heavy process exists. The request (key, class, estimate, fingerprint) is built by modules of the snapshot (`🧭️invocation/🗓️schedule`), and the trampoline may import only Node built-ins; a copy there would run live code next to a sealed door, which breaks the guarantee.
A sound design, for the owner of the sealed loader: let the loader index the snapshot instead of parsing it (spans exist already for images) and decode a file only when a module imports it, so the base falls to the trampoline plus the modules actually loaded; or let the door hand a queued ticket to a small waiter process started from the same snapshot with a "wait only" entry kind (its own closure: scheduler store, ticket client, policy), and re-enter the full door when admitted. No test of the module graph for the waiting phase was added because there is no such phase to assert yet; the existing startup law (`🚪️door/🧪️tests/🚦️startup`) already asserts it for light commands.

### Other findings
- `🚪️door/🧪️tests/🚦️startup` has 2 failing tests that are not from this work: help now reaches `🧭️routing/🏠️workspace` and the build caller no longer has the `createRequire` literal the second test counts (another agent's edits in those files).
