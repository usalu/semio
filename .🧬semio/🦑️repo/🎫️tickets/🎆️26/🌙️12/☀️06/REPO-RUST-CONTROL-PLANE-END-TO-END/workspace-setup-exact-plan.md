# Workspace setup exact planning

The bootstrap CLI regression showed that `repo run workspace:setup` asked the resident planner for `*:*`. Ordinary exact `run` arguments resolve to a graph closure with named roots. The client projected only the direct-task variant, so it used the roster wildcard for an exact closure. The resident roster path can then request every task present in the loaded slice. The client now sends `workspace:setup` as the root and leaves the original invocation and dependency closure intact.

The dependency regression also found that the resident task index discarded authored strings such as `repo-mcp:install` as if they were local task names. Native graph projection preserves the authored string, and the graph admission walkers already follow that exact cross-project edge. The resident task index now follows it as well. Local names and `^target` use the existing paths.

The language-neutral fixture resolves `workspace:setup` through the public invocation planner and feeds a neutral graph with an authored cross-project edge into the actual resident task index. Independent SQLite recursion checks the reachable setup tasks. The resident plan includes both cross-project install/build and the local dependency chain before setup, retains setup as the only scope root, and omits unrelated targets. The original source failed on `*:*`. With only root projection fixed it still omitted the install and build prerequisites. The combined fix passed the new test with 15 assertions, the existing planner request test with nine assertions and the exact bootstrap terminal-hook test with 62 assertions. The scoped diff whitespace check passed.

Only focused tests ran through the sealed Repo entry. Workspace setup, a build and rollout were not invoked.
