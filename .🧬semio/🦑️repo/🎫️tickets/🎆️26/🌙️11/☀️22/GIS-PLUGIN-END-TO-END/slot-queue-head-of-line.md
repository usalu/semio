# Compiler Slot Queue Head-of-Line Observation

During GIS warm pass `wIeHcrF`, the shared unit-cache root `.cache/b/r/m/u` had compile-slot claims `0.lock` by PID 21776 and `2.lock` by PID 21191. Both holders were live and each had `SEMIO_UNIT_CACHE_SLOTS=10`. Slot 1 and slots 3–9 had no claim files. The oldest ticket was PID 21214 with `SEMIO_UNIT_CACHE_SLOTS=1`; PID 21450 also had one slot, and GIS XML wrapper PID 22282 was third with ten slots. Two later waiters also requested one slot. All observed processes used the same unit-cache root.

`acquireSlotV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts` lets only the globally oldest ticket try its own eligible slots. Thus the oldest one-slot waiter can try only occupied slot 0, while the ten-slot GIS waiter cannot claim free slot 1. This snapshot proves a head-of-line opportunity; it does not prove a deadlock or that either holder made no progress. The wait has a bounded timeout and the broker remains authoritative for memory.

A future queue fix must record each ticket's slot eligibility and preserve atomic claims, fairness among waiters competing for the same slot, stale-holder handling, cancellation and broker admission. No lock or process was modified and no build was started.
