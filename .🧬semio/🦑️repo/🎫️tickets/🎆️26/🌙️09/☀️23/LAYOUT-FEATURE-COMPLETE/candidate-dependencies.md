# Plugin candidate dependencies

Restored the missing lifecycle dependency owner. Replacement validation builds the required active graph with the candidate substituted and delegates version, missing-edge and cycle validation to the existing framework planner. Unload protection checks direct required dependents and excludes on-demand edges.

The language-neutral cases cover successful replacement, incompatible dependent pin, missing prerequisite, cycle and on-demand edges. Graphlib independently checks graph acyclicity and the fixture checks missing edges and exact pins. Focused candidate and existing group-planning suites passed: 15 tests, 25 assertions, run 20261226T212400982Z-15914-dokx77. Before implementation the candidate suite failed at its missing import.

Concurrent caller expansion also requires local manifest projection and prerequisite reservations. Reservations cover the required transitive closure, reject a busy prerequisite without partial acquisition, share counted ownership per operation set, and release idempotently. The focused suites now pass 18 tests and 34 assertions, run 20261226T212542233Z-21246-it6w8b.

The install and reload callers also require a scoped dependency-wait guard. It rejects self and transitive wait cycles, counts concurrent edges and clears them in finally even after rejection or cancellation. Focused suites pass 19 tests and 42 assertions, run 20261226T212719591Z-26082-guu2fv.
