# Proposal: a series of short runs is one stream of work

## Today (read from the source, not measured)

- The warden books a `bun test` tree that runs without a grant as `unadmitted-run` with `max(class admission 1024, unadmittedNeedMinimum 1024, measured)` MB (`🛡️warden/🔁️loop`, `flagUnadmitted`).
- The claim is bound to the pid and ends with the process. A charge for what the tree really holds starts only after `idle.adoptedAfterMilliseconds` (`📏️decision`, `idleHostMegabytesV1`), so a run shorter than that is always charged 1024 MB.
- A series of such runs therefore keeps about 1 GB (2 GB with two at once) booked without a gap, and a queued 900 MB compile does not fit.
- Learned peaks exist (`📈️memory-peaks`), but their records are keyed by Cargo targets. I found no record for test files.

## A. Start a claim from the learned peak of its class

- Class key: (subject kind, checkout, normalized program and file), with the class (`test`) as fallback when the file has no samples.
- The warden already samples the tree. When a claimed tree ends it records the peak in the existing peak store (new target kind `test`, same p90, history and atomic files).
- A claim starts at `p90 + claimGrowthMargin`, at least `unadmittedCancelMinimumMegabytes` (256), at most the class admission (1024). The existing claim growth raises it when the tree grows.
- Without samples it stays 1024: unknown is never treated as small.
- Risk: a test that suddenly needs much more. Claim growth (256 MB steps, 5 s cooldown) and the warden's memory guard cover it.

## B. One claim per series

- Series key: the parent's pid plus start time, and the class. The launching shell, agent or runner is the series.
- The claim is held by the parent, not by the child, sized as in A times the number of children alive at once. It is released after `seriesGapSeconds` (10) without a child of that class, or when the parent ends. An unknown parent state releases nothing.
- Gain: no release and new booking between two runs, so the queue sees one stable number.
- Cost: between runs the room stays booked. With a queued waiter the claim must be given up at the next gap: the next run of the series queues behind that waiter. Without this rule B makes starvation worse.

## Recommendation

1. A first: it removes most of the number (the small test files I have seen need far less than 1 GB, to be confirmed by the first recorded samples) and needs no new ownership rule.
2. Then only the fairness half of B: a series that already ran N times does not overtake a waiter that is older than the series' current run. This can use the same series key without sharing a claim.
3. A shared claim only if measurements after 1 and 2 still show churn.

## To measure before building

- Peak of the resident test files (distribution, how many stay below 256 MB).
- How often a queued request is passed by an `unadmitted-run` claim booked after it (the gate's decision trace).

## Tests

Language-agnostic cases (series of runs, one waiter, sample history) with the decision replayed by a Python or SQLite oracle, as the neighbouring decision cases do.
