# Response delivery during reply contention

A completed retained response previously retired its source even when the shared reply lock was busy. The original sender now distinguishes lock contention from an unavailable receiver. The reactor keeps the original response when contested and retires it after delivery or receiver shutdown. Manual document handoff uses the same delivery path.

The older chunked response route now commits the assembled body under the accepted reply lock. When the lock is busy, the buffered prefix stays resident and the reactor retains the original event. Byte quota and allocation failures settle through the same retryable terminal path. Assembly checks the byte limit before growing the response buffer. The reactor includes the retained event in `events_pending`, so a contended event keeps its turn runnable. The production job-completion route uses the separate local `RequestFuture` slot, which has no shared reply lock.

The actor unit regressions hold the actual shared reply lock. They check that a complete response retains its original buffer address during contention, that a later retry delivers it once, and that a duplicate stays unavailable. Chunk vectors cover exact prefix and suffix delivery and the overflow fault. They require zero wakes during contention, one wake on settlement, and funded receiver cleanup. Independent Rust grammar checks covered eight edited sources. Ajv validated the neutral vectors and Node Buffer independently reproduced the expected bytes and quota result (20261229T184508536Z-50194-nrwtl8).

The actor's three-case native run is waiting for admission (20261229T184601183Z-50764-q46qvl). The installed Pages release predates these Rust edits.


The actor build compiled successfully and both native contention cases passed (20261229T184601183Z-50764-q46qvl). The third, independent exact-cancellation case reached cleanup and panicked because the fixture looked under `cancelExact` for a limit declared at the fixture root. It now reads the root limit once and uses it for both release loops. A fixture walk verified all remaining case keys resolve under `cancelExact` (20261229T192029779Z-35623-hw5m1a). The exact cancellation retry is 20261229T192122966Z-36335-g1g8nf. The production response source is unchanged by that fixture repair.
