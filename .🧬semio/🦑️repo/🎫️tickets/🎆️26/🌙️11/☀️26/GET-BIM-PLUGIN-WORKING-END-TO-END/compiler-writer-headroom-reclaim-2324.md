# Compiler writer headroom wait

The native cargo-unit-hashes-lease owner wires its reclaim callback to unit_hashes::collect. While admission waits for space, or a decision is unavailable, ledger::admit repeats the callback at the configured two-second interval; if a pass claims reclamation but the next sample shows no increase, it waits the thirty-second watch interval. It remeasures and adjudicates again. A different wait reason does not imply the same cadence.

Collection includes temporaries, stale unit hashes, budget and lane sweep. The sweep evaluates current liveness, lane claim, restart hold, retention and pressure; a product lane is not guaranteed removable immediately when its child settles. If eligible, the ordinary owner can reclaim it without another external collector. No process, cache, raw derivative or receipt was changed.
