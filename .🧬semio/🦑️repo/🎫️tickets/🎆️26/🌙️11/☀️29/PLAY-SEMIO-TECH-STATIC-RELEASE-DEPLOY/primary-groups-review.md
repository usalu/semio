# Primary Groups Review

Reviewed the live cargo planner, component-pass contract and schema, and primary-group fixture, oracle and tests. No build, source edit or activation was performed.

## Findings

1. The test uses /tmp/group-test and slash concatenation for manifests. On Windows the resolved group manifest has a drive and backslashes, so the valid fixture fails discovery. Construct both with platform path APIs.
2. Grouping changes Cargo invocations and, with CARGO_RESOLVER_FEATURE_UNIFICATION=selected, can change dependency feature sets and compiled behavior compared with the former all-selected pass. The planner guarantees package coverage, not output or ABI equivalence. The Python oracle only partitions names. Compare actual resolved graphs, features and behavior before activation.
3. An explicitly restricted workspace inventory is documented as supported, but every declared group is validated against that restricted inventory before mode or component filtering. A declaration valid for the full repository throws when supplied an inventory containing only another workspace. Clarify full-inventory requirement or validate against full discovery before projection, and test two workspaces. The nativeBuildPipelinePlanV1 route uses full discovery.
4. More planned groups mean more unit-graph operations: the driver schedules one per pass before building. Schema allows 64 authored groups. This adds planning work independent of later serial compilation and warrants measurement and admission review before large activation; it is not proof of failure.

## Verified boundaries

Within a discovered workspace and mode, a name cannot be assigned twice, including duplicate or overlapping groups; duplicate members within one group are schema-rejected. Different modes or distinct workspaces are distinct. Each package matching the component filter lands in exactly one authored group or remainder; empty selected groups are suppressed without renumbering later groups. Groups resolve against the exact discovered Cargo manifest and their lean flag is checked against the profile classifier. With absent policy, existing pass IDs and grouping remain unchanged.

Group IDs are ordinal in declaration order: insertion, reordering or removal renumbers later groups, and even one authored group gives the remainder a -g suffix. This is safe only as a plan-local identity. Stage paths include the pass ID, while storage growth keys use profile, target and sorted package names. Review external users before assigning durable meaning to these IDs.

Each original group gets a separate unit graph and provenance closure; dynamic sub-batches use their parent graph conservatively. Before reclaim, the driver unions graph identities of all unfinished batches and waits for completed-pass provenance, so a future group matching dependency remains live. Graph unit identities include package, target, platform and features; build-script-run identities are coarser. This source review does not prove disk liveness under every concurrent schedule; add a real overlapping-group test covering shared dependencies, differing feature sets, stage completion and serial reclaim. Provenance custody alone does not establish semantic equivalence.
