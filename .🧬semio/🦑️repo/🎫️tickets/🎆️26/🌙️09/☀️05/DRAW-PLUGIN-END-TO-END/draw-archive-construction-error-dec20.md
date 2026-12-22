# Archive Construction Typed Failure Audit

The held guest E0277 also exists in the live `🎞️command/📥️custody/🛂️manifest/🦀️.rs` `admit_archive_abandon`: its lazy factory returns `OriginalTurnFailure`, while the shared `built` construction helper requires `ValueError` (`JsonBorrowError`). The sole caller’s factory calls `runtime_instance_cell`, which returns a real `Fault` if the authority is busy or the instance is unknown.

The construction owner `🧵️job/🏭️construction/🦀️.rs` admits and quotes the complete work before the factory runs, owns the Source/effect frame, and retains the actual child and source failures for funded retirement. Its step and settled constructors currently accept a `RetainedWorkOutcome` fixed to `ValueError`. A direct conversion to ValueError erases the original typed Fault; substituting a sentinel makes the retained construction receipt differ from the actual failure; evaluating the factory outside admission changes its ordering and potentially its custody. No existing constructor taking `OriginalTurnFailure` was found in the job owner.

A correct repair requires either a genuine typed constructor and retained failure representation across that ownership boundary, or a separately proven restructuring that leaves the lookup and factory behind the same original grant and preserves the Fault and all settlement failures. No compiler launch was made by this audit.

## Repair

`admit_archive_abandon` now checks the same settled construction quote, turn ceiling, fuel, and yield gate before invoking a fallible preparation closure. The exchange preparation holds an immutable borrow of the actual instance registry, validates that the target exists, and returns an infallible constructor. Only the constructor invoked under `built` clones the exact held Arc and allocates its Box. An existing recovery owner bypasses preparation. Busy and missing lookups keep their original typed Fault; the registry borrow is held only synchronously across this operation.

The schema-neutral `archive-admission.json` fixture and Rust regression cover a denied grant, a typed authority Fault, and bypass when an owner already exists. An independent SQLite query validated all three fixture outcomes. Rust compilation/test was not started during the active standard Draw launch; that launch must supply the actual compilation verdict.
