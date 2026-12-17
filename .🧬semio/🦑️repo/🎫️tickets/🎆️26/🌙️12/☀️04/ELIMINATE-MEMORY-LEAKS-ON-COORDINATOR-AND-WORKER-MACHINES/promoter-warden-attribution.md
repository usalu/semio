
## Own-process kernel footprint follow-up

The Darwin kernel `phys_footprint` of `process.pid` is a trustworthy lower bound for that one process and avoids the prior PID attribution gap when paired with the current process's authenticated fresh grant. However the capacity owner's timer cannot run during synchronous serialization and hashing in `📤️promotion/🟦️.ts`, and that promotion owner checks cancellation at the beginning of capture rounds but does not check it after capture before later snapshot and pointer publication. A timer-only abort therefore cannot be shown to interrupt a growth peak or prevent publication after cancellation. Safely adding this guard requires a separate change to the promotion owner's cooperative checkpoints and publication/cleanup tests. No production changes were made.

## Cooperative publication fences

Promotion checks cancellation immediately after capture, at validation and load entry, and after the asynchronous steps before snapshot and pointer publication. A cancelled staged attempt releases only the stage lease it actually acquired; immutable, unreferenced snapshot or receipt files may remain for normal collection. The staged commit owner also checks cancellation before the pointer write. Synchronous serialization and hashing remain non-preemptible, and no Warden monitor was added.

The language-neutral fixture exercises post-capture, pre-snapshot and pre-pointer cancellation in staged and ordinary modes using the actual promotion owner and filesystem; an injected successful loader avoids a heavy child. It checks that no pointer or stage lease remains, with SQLite independently counting leases. Together with the existing reservation-tenure suite, pinned Bun passed five tests with 62 assertions.

## Verified commit cancellation

The capacity signal now reaches the verified commit port and the staged commit owner. Verified orchestration checks the signal before and after the candidate and while committing or repairing a group; an interrupted group uses the existing rollback and stage-discard path. The candidate launcher itself is unchanged, so an already-running candidate is not forcibly interrupted.

A neutral two-case fixture using actual staged door and kernel snapshots aborts after candidate completion or just after the kernel pointer moves. Both cases leave the original pointers in place and release stage leases; SQLite independently checks the number of attempted commits. The focused run passed one test with 14 assertions. The shared agent also ran the full verification suite successfully (35 tests); runtime Bun tests do not establish TypeScript typecheck.

## Darwin cooperative guard

Fresh tooling publication now uses the Darwin kernel footprint of its own process as a conservative lower bound. Before polling and at each sample it requires the exact live grant id, this process as holder, a retained reservation and no lending. It cancels cooperatively only when the process exceeds that reservation by the existing Warden over-grant margin and a fresh Warden state indicates moving memory or guard/danger. Unsupported or unavailable native footprint and other owners do not start a timer; inherited grants do not use this guard. The timer is stopped on cancellation and on scope exit, while the booked grant remains held until work and rollback settle.

The language-neutral fixture compares cases to SQLite and checks a later overrun, unavailable footprint and external cancellation. The capacity tests check reservation tenure during cooperative cancellation. Pinned Bun passed eight tests with 66 assertions. No live promotion was run. This remains a cooperative checkpoint measure: synchronous serialization cannot be preempted, and a single-process footprint can miss memory charged to children.
