# Note Reconcile Retry Custody

`🗑️generated/note-stock-archive-admission.err` records local `prototype-00` units returning `admission-tempfail` after 120 seconds awaiting local memory admission while Cargo held their unit locks. This is the authored temporary failure that frees those locks for an outer retry. The subsequent warm generation `wRYl2Uq` selected lane `pcc1fbd` again, then failed at the storage gate with `ports.reconcile is not a function`.

`components/runs/wRYl2Uq/r/report.md` describes only that later 24-second failed attempt: no compiler units or passes, no source files hashed, and no final recheck. It is not evidence that the earlier local Wasm attempt made no progress, nor evidence of a linked or published model.

At inspection, `pcc1fbd/semio-snapshot-root.json` names the exact managed cut `/Users/ueli/.l/3f08/c/8c2be282d07d`; `lane.json` records Note, the matching origin and a restart hold through 2026-12-20 19:30:33.191 UTC. The existing public owner supports `repo components describe note --profile prototype --facet model --snapshot-root /Users/ueli/.l/3f08/c/8c2be282d07d`. It holds and validates the cut and uses the ordinary model build and publication owner; it also writes semantic descriptor pairs. Same workspace, crate set, physical source root and profile make the recorded lane eligible for warm selection, subject to fresh custody, capacity and pool selection, not guaranteed reuse. The stock prototype live model ingress does not itself provide this arbitrary-cut selector. The repaired reconciliation implementation must actually be loaded by the invocation; the existing failed report does not establish that.

Read-only inspection only; no build or production edit was performed.
