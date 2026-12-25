# 🦭️ Seal fault: every stale typed-operation fault settles exactly once (2026-12-24)

Shell TypeScript only. No new user-facing text. No cargo, build, type check or git writes.

`E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`

## Change

| Tree | File | Change |
|---|---|---|
| live, ccx | `E/🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts` | `accept` routes a fault page as soon as a turn carries it (foreign or unowned: park or settle; own stale: settle and keep as the call fault). `consume` skips accepted pages and throws only after all pages. A second own fault, an evicted one and one left at `close` settle their waiter. A stale fault settles once. |
| live | `E/🧪️tests/🏁️operation-fault-settle/🟦️.ts` | the harness history now moves for undo/redo; new law: unchanged history is `not-applied`, told once, not rerun |

The four law rows changed in the live harness ("undo/redo … reported stale … is sent 1 time(s)") expected `applied` while the stubbed history never changed, which contradicts the A4 rule. Their assertions are unchanged. ccx does not have these laws.

Repeat or tell: a stale command is rerun by its dispatch (never undo/redo); the program repeats its own overtaken background work (logged); anything else reaches the person as before.

Patch (ccx before → after): `seal-stale-settle-1224.patch`.

## Tests

| Suite | Live | ccx |
|---|---|---|
| fault-notices (bun) | 26/0 | 26/0 |
| host-cancellation | 1/0 | 1/0 |
| typed-download | 6/0 | 6/0 |
| started-operation-owner | 3/0 | no such file in ccx |
| program-dispatch A4 | 2/0 | 2/0 |
| operation-fault-settle (vitest) | 37/0 | 29/0 |
| operation-settle (vitest) | 6/0 | 6/0 |
| plugin-runtime-suite (vitest) | 163/0 | 163/0 |
| framework-plugin-runtime (vitest) | 20/0 | 20/0 |

- No law fails under its own runner. `repo test-file` runs `operation-settle` with bun, where two laws fail on the missing `vi.advanceTimersByTimeAsync` ("duplicate early completion is consumed only once", "limits and watchdog remain global across handles"); under vitest it is 6/0.
- Live runs used `repo test-file` (operation-settle also vitest directly); ccx runs used bun and vitest with a scratch policy.

## Open

- No type check.
- `consumeTypedOperationEffects` without a call still throws at the first fault; no production caller does that.
- An own non-stale fault is still thrown by `consume`, not held at `accept`; if the call fails before that, its input ends with that failure.
- `dispatchDirectBrowserActorAction` still reruns any stale command, undo/redo included (open since the A4 fix).
