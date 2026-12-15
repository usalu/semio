# MCP hold-and-wait: a lane-loan borrower parked its own follow-up (2026-12-14)

Root `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

## Cause
Candidate checks:
- `persistentOperations` rule: not involved. It only changes the loan check and `alone`; the observed grant is a plain `command`.
- Self-blocking by the same pid's grant: this is the cause, through the light lane loan.
- "Held back by the host itself (nothing of ours)": only the display (`hostBlockersV1`) for a `queue-order` wait that has no blocker row. It is not a cause.

Reproduction (`$T/mcp-hold-and-wait-repro-dec14.ts`, the exact rows: borrower `command` 2048 MB reserved / 212 MB observed, pid 91164; service 320 MB pid 91164 waited 3251 s; command 3978 MB least 768 MB other pid; 7062 MB available of 16384 MB, shipped policy). With the grant marked `admission.rule = lane-loan`, both waiters get `wait / queue-order`; without the mark both are admitted by the lane (`light-lane`). So the 2048 MB grant of the resident `dev mcp stdio` was admitted as the lane-loan borrower (head of the line whose need fits only with the lane).

Two rules of `lendHostLaneV1` / `hostLightLaneV1` then made a permanent deadlock:
1. While any lane-loan grant runs, the lane is booked as fully taken (`held = room`), and every small request that the full evaluation would admit is turned into `queue-order` "until the borrower ends". A resident borrower never ends, and the request is 0 MB short in the memory sense, so it is parked for ever.
2. The rule did not distinguish the borrower's own process: its follow-up (`interactive-service` 320 MB, same pid) waited behind its own loan (hold-and-wait). The other waiter (small by least need 768 MB) was parked by the same rule, and `repo capacity status` blamed it on "root:dev mcp stdio waiting ahead".

Parked waiters never became head or barrier (the demotion happens after the decision), so the blocking was the demotion itself, not a line; (c) is satisfied by the bounded hold below plus the test row of a heavy request behind a parked one.

## Fix
- (a) A small request whose pid equals the pid of a running lane-loan grant is never demoted and is judged by the lane as if no loan ran (`hostLightLaneV1`: `heldFor`, Rust `held_for`): its follow-up is admitted (`light-lane`) within the lane room.
- (b) The loan hold is bounded: a small request of another process is parked behind the loan only while it waited less than `wait.agingMilliseconds` (300 s in the shipped policy). Afterwards the decision of the full evaluation stands: it is admitted when it fits, otherwise it waits with the real reason (`memory`) and the existing refusal rules (`hostRequestNeverFitsV1`, `hostRequestUnreachableV1`) apply. No new policy field.
- (c) A parked waiter holds no line and no barrier; the vectors show the heavy request behind it admitted (fits) or waiting for `memory` (does not fit), never `queue-order`.

## Files
- `📏️decision/🟦️.ts`: `lendHostLaneV1` (owner pids, aging bound), `hostLightLaneV1` (`owners`, `heldFor`), docstring.
- `📏️decision/🛤️light-lane/🦀️.rs`: `loan_owners`, `light_lane` (`held_for`, `loaned`), `lend_lane` (parked set), docstring.
- `🧪️tests/🔓️loan-hold/{🧫️fixtures/🔣️.json,🐍️.py,🟦️.ts,🦀️.rs}`: new test (5 cases, the exact rows as case 1); registered as `loan-hold` in `📏️decision/📦️packages/🦀️rust/Cargo.toml`.
- `🧪️tests/🎟️lane-loan/{🟦️.ts,🦀️.rs}`: grant pids are now `100 + index` (they were `1`, equal to the pid of the first waiter, which the new own-process rule exempts); fixture and oracle unchanged.

## Results
- Red: the repro printed `queue-order` for both rows before the change (see Cause).
- Green: new TS test `🔓️loan-hold/🟦️.ts` 3 pass, 0 fail (Python oracle equal on all 5 cases and 11 waiters, plus the bounded-hold sweep). Lane-loan 1 pass, light-lane TS 2 pass, unreachable-head 2 pass, persistent-holder 2 pass (1 skip), service-first 4 pass.
- Host-capacity `🧪️tests`, `📏️decision`, `🎫️gate`: 132 pass, 2 fail. The two failures are the ones already recorded in `root-grant-gating-dec14.md` (`🎟️lane-loan/🌱️growth.test.ts`, `🦀️cargo-grant/selection-quote.test.ts`); they involve no loan grant (growth.test) or ask pricing and are untouched by this change.
- Rust: `loan-hold` and the changed `light-lane` code are NOT built (no cargo while the launch compiles); they mirror the TS by inspection only.

## Open
- The running `repo` binary (pid-held daemon) still has the old decision; the live deadlock clears only after the binary is rebuilt and restarted. Kill nothing by hand.
- Display: a loan demotion still shows reason `queue-order` ("an earlier request has priority"), and `hostBlockersV1` names nothing of ours. A dedicated reason naming the borrower would be clearer; it needs a schema reason, bilingual messages and Rust twin, and was left out of this fix.
- Generic own-process exemption beyond the loan (session cap `sessionLimited` counts a session's own held grants against its follow-up) was not reproduced and not changed.
