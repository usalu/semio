# First installation control handoff

After verified prefetch the launcher removes the completed download Cancel action and presents startup status. A first worker that becomes redundant ends the control wait immediately; controller acquisition and the ten-second fallback remain supported. All three paths remove the temporary controller listener, worker listener, and timer. A null controller change does not count as a first controller.

The three neutral mounted handoff cases failed before the change with stale download status; after the fix, the combined boot, offline-worker, and staged-release suites passed 60 tests.
