# Sealed group promotion failure reasons

The actual installed worker’s 07:12 failure record was `failed` after one round and two attempted promotions. That producer discarded the distinguishing data, so the record does not establish a cause and no fresh native entry was observed.

The live TypeScript sealed-group worker now persists a bounded reason on normal failed results. A nonzero reservation-wrapper result or unclassified wrapper exception yields `capacity-failed`. The promotion wrapper’s exact publication deadline code yields `capacity-deferred`, including when the deadline surfaces during an entry’s publication. An entry exception yields `entry-threw` and a returned status the group cannot use yields `entry-refused`. The terminal writer already spreads the result into its atomic group record. These reasons add no private exception text and do not alter retries, cancellation, exit codes, coherent-group selection or capacity accounting. The outer CLI exception handler continues to record its existing bounded message.

The real worker’s focused Bun suite first reproduced seven missing reasons at `20261228T072255280Z-51822-cv8wo7`. All 13 tests passed after the change at `20261228T072346564Z-56963-wf630n`. The independent SQLite event ledger checked the seven language-neutral failure vectors at `20261228T072410783Z-59409-jnrr07`. Scoped whitespace checks passed at `20261228T072346555Z-56965-71ctjz`.

No installed native promotion or fresh PDF release was obtained by this change. A later sealed-group run must serve the updated worker before its on-disk failures can carry the added reason.

## Actual worker readback at 07:32 UTC

A background promotion initiated by the regular fleet doctor invocation reported PID 70795. The persisted group result at `20261228T073242080Z-10931-a30hqm` was `failed`, one round, two attempted promotions, `reason: capacity-deferred`, after 300456 ms. Both active entry digests remained unchanged. This validates reason persistence on the real worker and identifies that attempt’s terminal cause. It does not establish a cause for the older unclassified attempt or mean the native fleet reader changed.
