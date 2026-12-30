# Spool memory investigation

The local spool role (PID 9935 at inspection) was a child of the fleet agent. Its RSS was approximately 2.3 GiB during inspection and later fell to 0.7 GiB. The conflict event log was 984 MiB and growing. Every spool sweep calls `recoverHoldsV1`, which calls `recoverGroupsV1` and its unconditional `repairTornRowsV1`; that function reads the entire conflict log, splits it, and retains parsed rows while finding torn entries. This explains the recurring allocation pressure, including when no group directory exists.

The spool supervisor restarts its child after exit, and upload workers are detached. Restart alone does not remove the repeated allocation. No spool-specific public CLI recycling command was identified. No process was signalled and no log was truncated.

An exact strictly bounded repair requires more than replacing `readFileSync` with a stream. The current algorithm joins invalid fragments across intervening valid rows, compares recovered rows to the whole input, and appends every recovered row in one write. Inputs and recovered batches have no size bound. A bounded design therefore needs an explicit record and publication policy or a disk-backed index and a coordinated cross-writer publication protocol, with tests for concurrent append, torn fragments, duplicate and closed events, and unbounded input. Emitting recovered rows individually would alter batch visibility and concurrent-writer behavior.

The Norms landing changes disable all overview-driven warm boots when `warmOnOverview` is false, preserve explicit opens, expose a localized product grid label and optional poster callback, and retain the default warming behavior. The full LayeredOverview component suite passed (62 tests); the on-demand cases use a JSON fixture and SQLite as an independent oracle.

Smallest sound options to evaluate:

1. Introduce a versioned maximum record and recovery batch size, then stream a stable file extent and recover one explicitly atomic bounded batch per sweep. Coordinate all conflict writers and specify continuation and concurrent append semantics before implementation.
2. Retain the unbounded existing input contract using a disk-backed index and a coordinated append transaction shared by all writers; this preserves a complete recovery batch but requires a cross-platform publication protocol.
3. Independently reduce repeated scanning with a durable checkpoint only if it preserves matching against earlier valid rows and is invalidated correctly by log replacement and concurrent writes. A checkpoint alone does not bound recovery memory.

## Narrow repair implemented

`repairTornRowsV1` now reads a fixed byte extent from one open descriptor in two passes: it reconstructs candidates while discarding valid rows, then scans valid rows to suppress duplicates and closed entries. It decodes UTF-8 across fixed-size chunks and retains the existing single append of the recovered batch. Memory still grows with individual lines, unresolved fragments and recovered candidates; the change does not claim a strict bound for arbitrary malformed input.

The torn-journal Bun suite passed five tests and 426 assertions, including the existing every-cut test and JSON fixture cases checked against SQLite. `repo test-file` could not execute the suite because its captured build snapshot failed an unrelated land-policy validation (`/recheck is required`); the direct Bun fallback passed. No process was signalled and no existing log was truncated.

The second pass indexes candidates by path and event identifier to avoid comparing each valid row with the whole candidate batch. A synthetic 64 MiB journal with one torn candidate completed in 0.67 seconds at 60,375,040 bytes maximum RSS (36,422,256 bytes peak footprint) on this host. The generated benchmark data was removed.
