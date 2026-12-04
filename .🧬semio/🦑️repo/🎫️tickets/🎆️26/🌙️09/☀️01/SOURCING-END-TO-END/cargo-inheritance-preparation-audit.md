# Cargo Inheritance and Preparation Audit

The remote-cache status manifest omitted an explicit root workspace, so Cargo resolved inheritance against the nested framework workspace; the main task owner identified and is correcting that deterministic cause. The root workspace containing the dependency does not establish which workspace Cargo selected.

Preparation publishes only members and exclusions but `publishMembership` reads and writes the entire owner manifest. Its read/check/rename is not atomic against an unrelated writer, so a concurrent edit after its equality check can be lost. This is a potential race, not evidence that it caused the reported failures. The preparation lease only protects participating preparation owners; resolving lost writes requires all writers to coordinate or an actual atomic compare-and-swap protocol.

The `Prepared member roster changed` diagnostic covers changed physical observations as well as member ownership. It does not identify a writer. Before this change, unsuccessful Cargo update or fetch exited before the existing observation freshness check, so a concurrent edit causing Cargo failure was propagated without replanning. The runner now checks cancellation and current observations on failure: a witnessed change uses the existing bounded typed replan; stable failures retain their original error object. Schema-backed update and fetch cases cover both outcomes, with SQLite as an independent decision oracle.

Validation: `repo test-file` on the replan suite passed all 14 cases with the four tested files unchanged on the live tree. The previously stale perpetual post-update churn fixture now reflects the initial escalation attempt followed by the four-attempt bounded replan.

The descriptor artifact prerequisite now delegates its Cargo child to the existing workspace preparation boundary, which preserves the authenticated source-edit proof and cancellation handling. Its producer-route regression and the existing same-child proof corpus passed together (3 tests); all 253 tested files remained unchanged on the live tree.
