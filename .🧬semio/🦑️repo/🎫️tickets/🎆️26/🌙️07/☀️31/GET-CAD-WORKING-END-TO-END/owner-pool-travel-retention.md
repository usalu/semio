# Owner Pool Travel Retention

The pool closure owner uses `.cache/f/owner-pool-closures/travel` for derivable digest-to-recipe hints and `c-<digest>` intake-claim directories. Missing hints fall back to a cache miss. The existing closure collector visits `e`, `l`, and `v`, but not travel hints. Its periodic and ENOSPC paths do not retire travel hints.

The worker pre-stage inode recovery invokes `sweepDiskV1` through the real disk writers. The `closure-layers` registry entry invokes `repo cache gc --area=graph-inference`, whose closure-store collector visits image `inference/selections`; it does not visit the machine-local owner-pool closure store. No safe existing owner collector binding for the latter was found.

The temporary age-based travel collector was removed after review: checking a neutral claim directory and then deleting a hint is not exclusive with a new claim, and source hints do not identify their associated neutral claim. Claim directories have no PID, and creating an exclusion claim itself needs an inode. A safe maintenance route requires an owner-defined exclusion protocol honored by both intake and collector, including behavior when the volume cannot allocate an inode; that protocol does not currently exist. No travel collector or pre-stage adapter is shipped here.

The independent owner writer correction remains: travel hint writes use the real filesystem writer when no test port is supplied and retry through the existing emergency closure collector on ENOSPC. The focused closure retention suite passed after removing the unsafe change: 6 tests, 341 assertions, including both source and neutral hint writes and the independent Python retention model.

No remote deletion was performed. The latest g1-m04 readiness trace advanced to the workspace graph retry and its preceding log reported approximately 223,913 free inodes. That external recovery was not caused by a signed deletion request from this work, and no causal claim is made.
