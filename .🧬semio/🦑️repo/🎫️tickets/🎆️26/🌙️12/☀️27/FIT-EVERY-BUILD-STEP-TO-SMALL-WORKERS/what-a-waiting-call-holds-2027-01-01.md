# What a waiting call holds, and how it waits small (1 January 2027, first answer)

> **Correction, 10:44: the totals below are too high.** I had counted in the files of Macs that had stopped publishing: at 10:44 those of g1-m06 (89 minutes old), g1-m11 (3.5 hours) and g1-m22 (4.5 hours), together 20 calls with 3.0 GB. Fresh files at 10:44: **66 calls on 9 Macs hold 11.4 GB**, g1-m21 alone 26 calls with 5.4 GB. Listed by kind: `cargo` 21 calls 4.9 GB, `command` 28 with 3.4, `exec` 2 with 1.0, `tool-query` 5 with 0.7.
> **Services that stay: none.** All of them came from the old file of g1-m11. They are the light fronts of MCP servers; they serve their client while they stand in the queue, only their booking waits (`🪶️front`, `bookMcpFrontV1`). There is nothing to save there by waiting outside.

## Where the memory is (published `waiters.json` of 11 Macs, 07:50)
66 calls waited, holding 14.4 GB in all; the longest of each Mac are listed by kind:

| Kind | Calls listed | MB together | Largest |
|---|---|---|---|
| `cargo` | 19 | 4,281 | 353 |
| `command` | 29 | 3,940 | 449 |
| a compiler unit that waits to grow | 2 | 1,766 | 1,119 |
| `exec` | 2 | 1,017 | 532 |
| `tool-query` | 4 | 729 | 675 |
| `interactive-service` | 4 | 510 | 147 |

A `cargo` of ONE program waits at 17 to 18 MB, one of five programs at 239 to 353.

## What one call is made of (measured on the hub with a capacity folder of its own, `waiting-call-by-program.py`)
| Program | MB | While it waits |
|---|---|---|
| native `repo` | 7 to 10 | waits for its child |
| door, `🚪️door/📜️script.ts` | 64 to 115 | waits for its child |
| door role | 19 to 24 | waits for its child |
| kernel | 119 to 262 | stands in the queue |
| together | 268 (`capacity run`), 271 (`exec`), 468 (`typecheck`) | |

The order today: native `repo`, then the whole runtime, then the question. `typecheck` even reads the sources first and asks after 18.6 s. A program that loads only the gate needs 24 to 32 MB.

## What exists already
- **The native `repo` can park a request before any bun starts** (`🅿️parking`, in the installed program). But it lets `maximumSpawnedWaiters` = **8** calls start their runtime first. Eight times 270 to 470 MB is 2 to 3.8 GB, which is what the fullest Macs show. The 8 is compiled in: changing it needs a native release.
- A request can keep its place in the queue (`queuedSinceMs`), and a grant can be handed to the process that replaces another (`🤝️handover`).
- `process.execve` works in our Bun: same process number, exit code kept, memory gone (tried).
- Giving memory back without leaving (`gc` and `shrink`) is not enough: 69 to 57 MB in the door.

## Part 1, TypeScript only: wait outside
1. A call that is not admitted within 30 s writes down its request and its time of arrival, and ends in order, giving its leases back.
2. The door sees that and replaces itself with a small program that loads only the gate. It stands in the queue with the same request at the same place, so the gate still sees every request and can let a small one pass a large one.
3. Once admitted, it replaces itself with the door again and hands over the grant.

Only for the first question of a call that holds no grant and inherits none. What the call had done before asking is done again (`typecheck`: about 18 s).

**Expected:** about 35 MB instead of 268 to 468, so 230 to 430 MB less for each such call. For the listed `command` and `exec` together at most about 4 GB over all Macs. NOT covered: `cargo` with five programs (I do not know yet which call starts it), units that grow, calls inside a larger one.

## Part 2, native: 8 becomes 1 or 2 on a Mac with 16 GB
With the danger that one large request at the front then holds up small ones behind it, which nobody sees any more: on g1-m21 an `exec` of 3,192 MB has waited for over six hours. So only after part 1, and perhaps not needed then.

## Nobody waits for the dead
- A waiting program already ends when its REQUESTER is gone: TypeScript asks in every round, and the native door names itself as requester.
- But the native `repo` itself goes on when ITS caller dies. That is what `callerAlive: false` shows: six calls at 07:50 on four Macs.
- `callerAlive: false` is no proof by itself. A call started on purpose without a caller (`nohup`, a service, our own detached runs) looks the same, and the gate's own text says such a process is not abandoned. So the rule has to be: the caller lived at the start, is gone now for a minute, AND the output goes nowhere (a broken pipe or a closed terminal). An output into a file counts as wanted.
- The place for that is the native `repo`, since it is the one that stays. In TypeScript the door can do it: it knows its parent's parent at the start.

## State at 09:35: part 1 is built
| Stage | Sum | Files | Tests |
|---|---|---|---|
| `a-restart-is-supervised-through-the-door-role-stage` | `589c4985…` | 7 | in the line: `e0809382-1798794419186`, 5 files |
| `a-waiting-command-waits-outside-stage` (after the first) | `80f87f6c…` | 17 | both together in the line: `wait-outside-joint-CHECK-ONLY-stage-a14b662b-1798795950187`, 15 files |

**Found on the way: a restarted command keeps its old kernel loaded.** The door names itself as the supervisor of restarts, but since the door role stands between door and kernel, the kernel's parent is the role. So the kernel does not recognise its supervisor and starts a whole new door below itself, with all of its own memory still held. Seen in the running graph read: token 52453, kernel's parent 52549. It happens with every restart (a source edited meanwhile, the wait for somebody else's graph, a moved stamp). The first stage lets the role pass the supervisor on. How often it happens on the Macs is not measured.

**Measured in a light copy, with real processes and the real gate** (a replica of door, role and kernel; not the sealed door itself): a command that is not admitted leaves after 30 s; the process its caller started stays alone in the queue; once there is room it starts the command again, which takes the grant over. Ctrl-C while waiting: exit 130, nothing left behind.

| While it waits | MB (footprint) |
|---|---|
| before, whole call | 268 to 468 |
| small program | 24 to 30 |
| with the native `repo` above it | about 35 to 40 |

**Under 20 MB is not reached**: an empty bun already needs most of this. That takes the native program (part 2).

**The rule for callers that are gone** is in the small program: the caller lived when the small program started, has been gone for a minute, and the error output can no longer be written. Tried with a caller that really dies (`outside/dead-caller.py`): with its pipe gone the command ended 68 s later, nothing left in the queue; with the output going into a file it went on waiting and came back when there was room.

**Not covered yet:** `typecheck`, `test-file` and `test-rust` (they do not run through the restart wrapper), services that stay (`interactive-service`), a grant already held while more is asked for, units that grow, Windows (no `execve`; waits in place as before).

**Before landing:** both test runs green, types, a look at the two files another Mac holds unsent, and afterwards one real waiting call on the hub with a capacity folder of its own. Both change the sealed door, and files in 33 of the 49 shared closures of the graph: they land before the next whole read, or after it.

**Way back:** `SEMIO_HOST_QUEUE_OUTSIDE=off` keeps a command waiting in place; otherwise lay the bases back.
