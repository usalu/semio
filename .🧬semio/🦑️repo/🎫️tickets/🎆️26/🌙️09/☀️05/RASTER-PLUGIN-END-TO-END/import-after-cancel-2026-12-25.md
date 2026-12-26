# Every import after a cancelled one does nothing (read on l2n; cause not proven, no patch)

**The two patches in 05:07 do not cure it, by reading.** `queued-input-waits` only changes when the page reports queued input as unconfirmed. `cancel-after-rebase` only stops refusing a Cancel that names an earlier generation; here the Cancel is accepted.

**Candidate (unproven).** The guest keeps **one** natural file publication (`🧵️instance/🎟️natural-publication`). A cancelled one is retired only after its mounted operation has gone, its maintenance step ends and its input is closed, and it advances only while its source is driven. While that slot is held, a new source is not admitted. On the page the file action holds the instance's natural-source lane until the guest answers, which would give the "Cancelling import for good" picture.

**Decides it.** Log, for the second import: (a) does a natural-source page or control event leave the page for the worker; (b) what turn result or command ingress comes back; (c) does `sendNaturalFilesToActionV1` reach `track` (the band is created there, before anything is sent: no band means the page stops before sending, at file selection or `current()`).

"never a band" points at (c) first.

## 05:35, own reproduction attempt
In the built-in browser (pane hidden) on 6195 the *first* import produced no layer and no band within 20 s after `change` on the captured file input, so nothing about the second import could be observed. No conclusion.
