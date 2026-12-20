# Job Context Step Lock

The framework workspace owns `semio-framework-job`, whose dev dependencies include `semio-framework-job-context-step`. Its framework lock lacked that direct edge, though the step package already existed. The edge was added to the job package row. The root workspace declares job as a dependency rather than a member, so its lock was left unchanged.

Bun parsed the framework lock and confirmed the edge and package. `repo limits --strict` on the job manifest reports nothing near or over limits. No Cargo build was launched.
