# Capacity Accounting For Shared Process Observations

## Cause

The recorded admission roster `🗑️generated/routes/capacity-paired-health.json` contains two valid grants, `test-file rust-gate:check` and `edit-health rust`, owned by replica PID 85173 with the same boot and process start. Their 2,858 MiB and 2,857 MiB readings came from the default holder-tree sampling boundary. Both operations legitimately need leases. Each heartbeat was measuring the same process tree, and the decision summed the two observations as separate memory. That affected commitment, drained reachability, and the amount of used host memory attributed to unmanaged processes.

## Accounting

The default process sampler writes a coherent owner, scope, and amount in the existing stats sidecar. The durable grant record and its ownership protocol keep their existing shape. Readers verify that the measurement belongs to the same PID, birth, and boot and take its amount with its scope in one observation. The scope binds the exact sorted set of excluded process roots. A custom sampler, an explicitly attached process, an unproved owner, a different scope, or a stale owner cannot supply group credit.

Rust and TypeScript take the largest witnessed observation once for the shared physical tree and apportion that resident amount to independent booked grants in stable grant-ID order. For example, two bookings of 3,000 MiB and 1,000 MiB, with duplicate samples of 2,200 MiB and 2,100 MiB, still commit 4,000 MiB and leave 1,800 MiB unrealized. Job and CPU counts, session fairness treatment, reservation authorities, and queue-order rules are independent of this physical identity. The kernel's available-memory sample remains the only source for unmanaged attribution. Warden foreign footprint is never subtracted again.

## Neutral And Independent Checks

The predecessor failed the shared-tree case with 1,700 MiB unmanaged where the independent ledger expected 3,800 MiB. All four initial negative controls remained independent. The fix passed all six authored cases in Rust, TypeScript and SQLite. A matching scope improves budget headroom from 1,540 to 1,960 MiB in that controlled witness. A PID reuse, another boot, a different scope or missing evidence keeps the old conservative result. An additional case exercises both independent reservations above the shared measured footprint. TypeScript, the existing independent SQL admission model, and the isolated native Rust evaluator also passed 12 tests and 1,602 assertions. Ajv validated the enclosed stats witness and refused an invalid birth and a malformed scope.

The historic 2,857 MiB difference is the duplicated resident amount before downstream budget fraction and other active grants. It is not a forecast of the extra grant size available to another command.

## Live And Shared Source Evidence

The normal 3,072 MiB admission built the immutable combined CLI after waiting more than 18 minutes behind the old ledger. All six ordered-inventory files matched their independently selected release hashes. The 1d7af6b07d14 binary and exact link source hashes are in `🗑️generated/routes/capacity-observed-tree-cli.json`.

A separate admitted 768 MiB fixture opened two simultaneous independent grants through the live TypeScript gate and default physical sampler. Both readings were 30 MiB. The ledger kept two jobs and their total 512 MiB reservation, and assigned 9,542 MiB as unmanaged memory. The old sum would assign 9,512 MiB using that same kernel snapshot.

The final live run compared both the merged TypeScript gate and public Rust `repo capacity status --json` of the frozen CLI against the same two independent default-sampler grants. Both readers saw 27 MiB and 29 MiB observations and used only 29 MiB. TypeScript assigned 9,422 MiB unmanaged against 9,395 MiB with the old sum. Rust assigned 9,529 MiB against 9,502 MiB from its separately timed kernel snapshot. Both retained two jobs and 512 MiB of reservations. The normal gate reserved 768 MiB. Captured measurements and candidate digest are in `🗑️generated/routes/capacity-observed-tree-live.json`.

Five shared capacity files were subsequently replaced on the replicated checkout while sibling changes added nested-plan admission and moved Rust test entry points. The resulting merged source preserves the new maintenance and nested-plan contracts and Rust testing seam. After the merge, the focused Bun suite passed 32 tests and 955 assertions, and the independent SQLite and external schema checks passed again. The 14 post-merge material hashes are in `🗑️generated/routes/capacity-observed-tree-live-materials.json`.

## Reproduction And Materials

- `capacity-observed-tree-materials.txt` lists the authored scope. The native CLI witness, when published, includes the coordinated ordered-inventory files and the Cargo manifest and lock.
- `verify-capacity-observed-tree-oracle.py` reproduces the independent SQLite test and the saved paired health evidence. `verify-capacity-observed-tree-rust.py` compiles the actual decision files against the existing debug dependency cache and exposes the maintained Rust/SQL comparison executable.
- `verify-capacity-observed-tree-live.ts` opens two independent real grants under a disposable ledger with the default sampler. With an exact compiled CLI argument it compares native public capacity status to the same coherence equation.
