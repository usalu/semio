# Mutation Source Authority in Offloaded Units

The full failed snapshot contains both root markers. The offload planner still modeled an older authority rule: it found a `package.json` workspace and shipped that file with `📋️project.json`, whereas the current MutationLeaf derive requires a regular `📋️build-owners.json` beside `📋️project.json`. The per-unit projection therefore omitted the marker needed by the derive. The compiler report is consistent with that mismatch; it does not independently prove which worker executed the failed unit.

The planner now finds the nearest pair of regular markers and ships both, preserving the derive's boundary and refusing invalid or missing marker pairs. The regression fixture exercises root discovery and projected marker paths. The selected root test first failed on the old planner; after the change the focused offload paths suite passed 11 tests and 101 assertions through `repo tools exec bun -- test`. No full build or remote compile was rerun.

A final focused rerun after adding incomplete-nearer-anchor and non-file-marker cases passed 11 tests and 103 assertions on the live tree.
