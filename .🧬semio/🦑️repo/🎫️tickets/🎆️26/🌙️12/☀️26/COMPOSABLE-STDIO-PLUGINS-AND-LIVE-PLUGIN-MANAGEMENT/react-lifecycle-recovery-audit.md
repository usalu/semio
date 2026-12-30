# React lifecycle recovery

The local ShellHost lifecycle root has SHA-256 `de420a7b3088ef9ce4b31c4bb538bd9f8453bb021871252de953f350c924acd6`, 20,070 bytes and mtime 2026-12-28T21:12:19.367Z. Mesh reads g1-m17, m18, m20 and m22 returned the same content hash, with different mtimes.

`repo replica conflicts` records an exact recoverable losing write from g1-m11 at 1798492259566, SHA-256 `cfccd54801877339e3d990539b72447ef09d7d2b026b806b7814f1b49a1fd7ac`, 24,404 bytes, displaced by the current g1-m21 SHA. Its bytes were retrieved and independently hashed at `🗑️generated/react-lifecycle-conflict.ts` for the coordinating worker. The source includes selective removal tracking and the acquired-source selection predicate, including timestamp and tag checks. This is a genuine conflict loser, not an independently proven byte-identical capture of the December 27 Chromium-tested source. Compare against current sibling APIs and tests before applying.

See `react-group-source-rotation.md` for the Chromium receipt and `react-group-acquired-source-fence-audit.md` for the later race and required guard. No source or tests were changed in this audit.

The loser restores activation-tenure layout reset, per-ID withdrawal, candidate URL/tag and same-URL build-stamp checks. These behaviors correspond to the ticket Chromium and SQLite reports, although the receipts do not bind this exact hash. The displaced winner used a global pre-wait and a newer action-planner extraction; the recovered per-ID wait allows independent work to settle. The direct hook fixture now verifies cancellation and refusal of a held resident beside committed dormant suppression, using SQL case comparisons, in `20261229T133440515Z-22140-rvf0vk`.

The current barrel and activity.ts have separate WeakMaps, with different busy predicates. A direct replacement import is not behavior-equivalent: the barrel includes active invocation, actor and closing state; activity.ts includes tracked requests, actors, opening, retiring and disposal state. Tests mocking only one mask the other. The owner needs a unified activity authority or both predicates before changing imports.
