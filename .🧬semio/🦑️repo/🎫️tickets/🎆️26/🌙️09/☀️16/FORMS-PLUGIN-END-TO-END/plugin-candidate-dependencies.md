# ShellHost candidate dependency admission

The active install and hot-reload callers imported an absent dependency module. The restored owner uses the canonical kernel graph for required-edge and exact-version checks. Device-local nodes use the existing Shell selector and leave hub document closures separate. A candidate replacement is checked against every active dependent before publication.

Concurrent prerequisite waits track their own graph, reject cycles, and retire the wait after success or failure. Prerequisite reservations are shared until each publication owner releases them. A busy or suppressed prerequisite, including a transitive prerequisite, refuses reservation without leaving a partial hold.

The neutral fixture failed at the missing import in 20261226T222027569Z-12055-03fzxb. It passed all three tests in 20261226T222125287Z-55139-l4jvw7. The version-pin vectors also agree with the independent semver library. The subsequent combined 337-test suite passed in 20261226T222359947Z-47408-hgonfi. The exact React Forms linkage now reaches the remaining two document-transfer imports.
