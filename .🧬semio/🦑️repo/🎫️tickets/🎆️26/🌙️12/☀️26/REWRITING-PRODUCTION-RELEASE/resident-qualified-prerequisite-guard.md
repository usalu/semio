# Resident reached-prerequisite guard

The graph adapter previously discarded absent explicit `project:target` references. A reached task could therefore produce a sealed plan without an actual prerequisite. It now retains only unresolved qualified references as sparse task metadata, including the matching `graph.unavailable` reason when present. The planner refuses when it reaches such a consumer, before its pin and seal stages. Unqualified own-target and `^target` expansion retain their optional semantics; an omitted reference on an unreached task does not refuse the selected plan. Configuration itself is not globally rejected.

The language-neutral fixture `qualified-dependencies.json` covers a transitive omitted owner and reported resource cause, missing target of a present owner, an unrelated omitted owner, a resolved qualified edge and optional expansion. A recursive SQLite query independently computes the reachable missing edge. The test initially failed because the old planner returned a plan (run 20261228T071828959Z-765-2nr7lz). The complete focused planner suite then passed 9 tests and 31 assertions (run 20261228T072020001Z-8543-r4m4k1), including a selected-slice test that confirms no seal is written. No canonical build was run.

Resident implementation identity hashes its source modules, and seal storage is keyed by that identity; the running old process must be refreshed through the supported service lifecycle before the guard can affect new requests. This guard does not itself repair the missing producer or resource inference cause.

## Portable dependency normalization

The graph adapter now recognizes string and object `target` forms, strips the first `^` before identifying explicit qualified dependencies, and retains resolved qualified edges. An excluded-dependency request permits a missing project, while still rejecting a missing target on a present project, matching the portable task model. Qualified operations remain explicit even when an object carries project exclusions. Unqualified paths retain their existing handling.

The expanded neutral corpus checks those forms, caret-qualified traversal, optional unqualified patterns and exclusions. Its SQLite reachability oracle and a direct comparison with `planBuildTasksV1` agree. The regression failed before the change (run 20261228T072315709Z-23627-i5r12y); the complete focused suite passed 10 tests and 64 assertions (run 20261228T072526545Z-38126-1h61ph). No build ran.

An additional excluded-dependency fixture exposed a false refusal when an unselected present prerequisite had its own missing target. The guard now examines only explicitly selected consumers under exclusion, leaving the resident’s prior traversal unchanged. This case failed before the adjustment (run 20261228T072621879Z-45781-2ovh4k); the final suite passed 10 tests and 70 assertions (run 20261228T072639528Z-48177-rgq3dg), including SQLite and portable planner comparisons.
