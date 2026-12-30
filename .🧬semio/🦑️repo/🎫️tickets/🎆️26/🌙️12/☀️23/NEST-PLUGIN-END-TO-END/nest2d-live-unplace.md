# 2D unplace during a live run

A solver-only copy can be visibly selected and pinned, but Unplace previously silently emitted nothing because it looked only at authored placements. The command now explicitly refuses a selection containing a solver-only row with an English/German explanation. Authored selections emit a guarded single placement removal or one atomic guarded batch, so a peer move causes a conflict rather than removal of the newer pose.

The run session owns an in-memory excluded set, but it is populated by observing removal of an authored row; its hold interface takes placements and has no command to exclude a preview-only instance. Supporting actual preview-only Unplace requires a product choice and an explicit run-scoped or durable exclusion contract, including restart, multiuser and release semantics. No such policy was invented here. ClearUnpinned remains a separate path.

A neutral fixture and dispatch regression cover the preview-only refusal, two-row guarded removal and a peer conflict. Independent JavaScript checked the fixture's authored and preview-only identities. The native crate, solver, Store and mounted UI were not run.
