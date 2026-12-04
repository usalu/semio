ready to land: /Users/ueli/semio-wave-sp/1203/WS1/stage

# WS1 Why the workspace stage keeps failing (12/03 17:25)
Deutsch: Warum die Stufe workspace immer wieder scheitert; Ursachen typisiert, ein bewegter Baum wird abgewartet.

Queued `WS1 ... U1c,U3b,W1b,FR1` (same ready schema as W1b, different line; stacks on the FR1 attempts files).

## Measured, last 12 h (fleet store `ready-timings.json`, `ready-log-workspace-failed.txt`)
- 63 workspace runs ended not ok on 14 workers: 39 stage-failed, 17 interrupted (SIGTERM from supervisor or landing), 6 stalled, 1 timeout. No per-run cause is stored (only the last failure log per worker), so the cause table below is the last retained failure of each of the 14 workers (replay fixture in the stage).
- Causes: tree moved under the read 6 (m03, m14 export missing, m15 module missing, m06, m12 fresh snapshot never one moment, m08 stale graph publication until stamps moved again); host warden cancelled 4 (m02, m04, m07, m10); plan outgrew the 6553 MB it is given 2 (m01, m11); stage process vanished 1 (m16); graph cache headroom 1 (m13).
- Mechanism of the dominant one: run-many runs in digest mode on the live tree, its manifest names every file of the cut, any landing during a 10-60 min read makes the publication stale, the restart needs a fresh snapshot that must be one moment, and `captureLaneV1` gave up after 4 rounds (80 s at 20 s per listing under load 58) while the replica kept applying files.

## Fix
1. Fresh capture settles (`📸️snapshot`): with `fresh` it keeps taking rounds after the 4 declared, each after a doubling wait (250 ms to 4 s), until one listing equals the copy or 180 s pass; cancellable, en/de notice. Not-fresh captures unchanged. Policy, schema, texts, test with hand-derived fixture and Python model (12 pass); existing snapshot tests 29/29 and advance/gate/notices 29/29 pass.
2. Churn is `source-transient` (ready schema): 4 patterns (Export named ... not found, Consistent fresh source snapshot required, Stale graph publication ..., stamps moved again en/de). Retry starts a debounce after the tree is quiet instead of the exponential back-off. Replay of the 14 real logs: churn classified 1 of 6 before, 6 of 6 after, no other cause taken for churn (Python equal).
3. FR1 attempt record types workspace causes (stacked on FR1): source-churn, graph-plan-memory, warden-cancel, process-lost, graph-cache-headroom, external-stop (were all `unclassified`), en/de, rules in schema, Python oracle, 39 diagnosis rows incl. the 14 real ones; the oracle caught my own wrong label of m04 (warden, not SIGTERM). attempts + fleet-status + wiring tests pass.

## Already covered by queued stages (not duplicated)
- N7 (focused sealed read) and M2 (heap retainer) shorten and shrink the read: plan-memory 2 and the window of the churn. N2/G1 (admission, lost runner) own warden cancels. FR1 gives the record. W1b hides nothing here.
## Not fixed (remainder)
- Digest-mode manifest covers the whole cut, so any file landing during a read still restarts it; narrowing it to the read closure is correctness-sensitive (graph file map) and needs its own lane.
- m13: `prepareBuildGraphOptionalHeadroomV1` retires 0 bytes with 1.01 GB retained and 0.96 GB available: optional leaves held by readers; graph cache budget owner.
- Operator (no change made): duplicate host names m03/m06/m15/m16 (`repo fleet hostname apply`), m05 foreign 39 GB under wininit, m04 swap full, m09 daemon never ran, m11 launchers dead, m14 asleep.
## Proof / hygiene
Real-copy mirror (clone, 141 node_modules links removed, 0 links), nice 10, tsc on touched files: no errors in them. Mirror deleted, nothing running.
