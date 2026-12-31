# 🤲️ A graph plan's booking is lent out while it runs: does live exceed the host too?

30 December 2026, 20:15. Answer: **yes, live does it in the same way as gate B.** Shown by a test on the real gate with a simulated host, the same file on both texts.

Scene: a plan runs on a booking of 4,096 MB; its process tree waits, so the booking is lent; a neighbour of 3,000 MB moves in; the plan stops waiting.

| Case | Live | A + C + B |
|---|---|---|
| Control: nobody took the room | booked again | booked again |
| Control: a neighbour, room for exactly the booking | booked again | booked again |
| 1 MB missing | **booked again** (should wait) | the same |
| 1,000 MB missing | **booked again** (should wait) | the same |

The plan ran on through all of it. Runs in my own copies: 2 pass, 2 fail on each text. The official runs are started (see the logs' last line).

- So B is no step back here. It improves only the start of a plan.
- The cure belongs to the take-back in the gate (`🎫️gate/🟦️.ts`, the branch `verdict==="resume"`): it returns the booking without asking for room. What the plan does meanwhile (stop, or run on smaller) has to be decided there. A part of its own, after F.
- Test: `lent-plan.test.ts` with `lent-plan.json`, in `lent-plan-on-live-CHECK-ONLY-stage` and `lent-plan-on-chain-CHECK-ONLY-stage`. It becomes the red test of that part.
- Not run: the same with the native holder, and with real processes.
