# Bounded row thumbnail cache

The source contains eight independently retained entries, exact frontier/key/image alias matching, a resumable 48-work lookup, and one-entry controlled retirement. The neutral cases file names coexistence, each identity mismatch, short grants, a full cache, and preservation of seven entries during eviction. The Rust case exercises these paths and 128-work lookup turns. The source-level scoped repo limits check passed for both Rust files. The focused native test was requested through repo test-rust and remains pending; source inspection and limit checks are not native execution or browser evidence.

The independent JavaScript oracle uses lodash-es structural equality and reference identity. Its coexistence, seven mismatch and one-eviction checks passed in the Node REPL; it does not execute the Rust cache or establish cancellation, fuel accounting, renderer behavior, or browser output.

The separate recipient job factory leaf includes language-neutral cases and a Rust input-decoding test. Its scoped source limit check passed. The native job factory test has not run. The Rust case covers byte length, job identity and little-endian decoding; restored input, stale registry and close/cancellation require integrated native execution and are not established by that case.

The job close handoff now quotes only the current registry action, then a paid drained marker, the original input release, and a paid tombstone acknowledgement. The registry must preserve the exact slot and job tombstone until acknowledgement. The registry is not implemented or mounted. Its genuine snapshot lease must be retained through actor revalidation and result acceptance; a ready worker cannot finish before that handoff. This is source review and interface agreement, not a native lifecycle result.

Wake ordering review: reactor step_job retains Done until the body and source are closed, then spawned-jobs emits job_completed_event. A body close that waits for actor acceptance thus deadlocks when completion is the only wake. A separate registry may retain the read/result after the wrapper closes, but that ownership and independent cancellation/retirement must be proven before mounting.

The neutral recipient custody TSV and independent lodash-es reference cover five abstract handoff outcomes and pass as a model; no registry exists yet, and these checks do not prove the host wake, grant accounting, cancellation, or actual retained lease behavior.

The cache now exposes one-slot-per-turn borrowed enumeration tied to instance and mutation epoch; source tests cover eight entries and invalidation. Updated scoped repo limits passed. Native execution remains queued.
