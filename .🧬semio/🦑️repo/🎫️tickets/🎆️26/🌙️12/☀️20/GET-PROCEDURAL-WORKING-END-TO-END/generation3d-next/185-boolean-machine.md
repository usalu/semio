# ⏳️ 185: the boolean machine (design package P7)

Base: stack through 184b. Not compiled, not run.

`BooleanJob` steps a private body: copy → union → screen → merge → coincide → weld → imprint → cross → apply → classify → stitch → validate → publish. `boolean_solid`, `run_to_completion`, `compound_cut`, section, split and sheets drive the same units; `BooleanStage` is an alias.

For P8: `boolean_job`/`BooleanAdmission`, `step`/`step_budgeted`, `BooleanStage` are still there for the engine; `BooleanJob::united` takes compound operands; `work_body()` holds the detail's edges. One engine line removed (retirement impl of `BrepBooleanJob`: the job's state has no `RetireOwned`; nothing retired it).

Limits: cancel during publication leaves unreferenced entities (design §2.6); copy walks the session's arena slots, 64 per unit; dropping a superseded operand copy is one unit.

Reviewer: compile; `cargo test -p semio-framework-3d-brep-boolean` (`stepped`), engine `booleans`; receipts per unit in the host; unit order equals the former job.
