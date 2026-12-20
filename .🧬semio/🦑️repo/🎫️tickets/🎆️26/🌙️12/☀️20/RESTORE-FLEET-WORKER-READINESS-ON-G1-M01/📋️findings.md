# G1 M01 Fleet Readiness

- This machine identifies as g1-m01. The hostname tool planned `semio-g1-m01`, but sudo requires the local password; the operation was cancelled at the password prompt.
- The replica is running and connected to the shared store. Its status reported 14 overwritten files retained in `.cache/f/lost`, a held stale put from g1-m13, and an untrusted manifest pending verification. Do not discard, confirm, or replay the held put without inspecting and reconciling its contents with the current head.
- The conflict ledger reported 582 historical conflicts for g1-m01, including entries marked not retrievable. Retention of the 14 local files alone does not establish that all historical work is recoverable.
- Fleet readiness reported a stale 71-hour readiness record at native stage 1/5, with a recorded SIGTERM send failure. The detailed status also reported replica lag as a stage blocker. The readiness loop's failure to restart has not been diagnosed or fixed.
- The fleet mesh is running and reaches most peers. The machine was not verified ready or registered with the scheduler. No rejoin or destructive synchronization was performed.
- A separate shared snapshot promotion was reported in flight; this investigation did not determine its holder or fix the busy promotion behavior.
