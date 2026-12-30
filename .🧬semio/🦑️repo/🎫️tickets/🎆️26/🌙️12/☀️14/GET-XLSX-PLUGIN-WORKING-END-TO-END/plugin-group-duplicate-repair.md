# Plugin group planner duplicate repair

Removed the repeated reload-blocked, linked-closure, resident node and replacement declarations from ShellHost/plugin-lifecycle/group-plan.ts. Both reload-blocked and closure bodies were identical. The retained replacement implementation first resolves claimed staged prerequisites, excludes unclaimed staged modules and blocks inadmissible requested roots; the removed duplicate indiscriminately included staged modules. The retained path also preserves active connected owners when a resident replacement fails.

Focused Bun run: 29 passed across group-plan, neutral group-plan and group-steps suites. Added direct tests for unclaimed staged dependencies and isolation of a failed resident dependency; group-plan rerun passed 15/15. Full release browser scan remains with the release owner.
