# 🔎️ 174b: review of 174

Not compiled or run; `apply-all.sh --check` passes (114 patches).

| Finding in 174 and the stepped route | Fix |
|---|---|
| The live-handle difference around a whole call counted geometry other threads created between its three locks. | `recording_created` records per thread inside `with_kernel`. |
| Handles are deterministic per label: a call that registers elements of existing topology could dispose a handle another job publishes. | Only geometry labelled from the call on is named (`created_since`). |
| The stepped ledger disposed every surveyed element of an operand, held or not. | `Ledger` disposes only geometry labelled from the first step on. |

Consequence: element entries of existing topology stay registered until the host's retain sweeps them.

Laws in `direct-route`: several answers (operand, its elements and another thread's geometry survive) and an answer refused memory.

Open (leak only): brep mesh operators hold nothing; a busy lock on release is not retried.
