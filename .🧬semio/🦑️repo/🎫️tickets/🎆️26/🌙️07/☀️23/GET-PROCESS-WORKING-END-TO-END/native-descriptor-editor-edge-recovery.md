# Native Descriptor Editor Edge Recovery

The obsolete Process tree 24307 → 24311 → 31553 held `repo-8`; the obsolete Demonstrator tree 34355 → 34358 → 41823 held `repo-34358`. Process parent identities and start times were checked immediately before signaling the nested owners. Both held Editor manifests had SHA-256 `0fb4164fbf337635d792de1616e6f378700715af5d0013c8d8823041030ffbda` and lacked Process inferences as a normal dependency; both held Hub locks had SHA-256 `82d3d392d8b1ca8b9267e116fe67edfd82d7512a5c5c14b4d49a40efff1ac77a` and lacked the Editor lock edge. The current live Editor manifest SHA-256 `7e9fac78f6edce20059ac0fecbffe2d111120c30ef44fd390de3b39c8e61dbe8` includes the normal edge, and live Hub lock SHA-256 `f4416f7b9f77a68791a63d9ad27f5a215cd8047646d451e45da5449821158ee5` includes it.

The stale nested owners received SIGTERM; the Process outer repo wrapper also required SIGTERM. All six original PIDs exited. Their preserved generated status records report exit 143, zero named tests and stale source `2460841472e0`. The separate Robotic fallback was not modified.

Replacement `full-d1203-process-descriptor-editor-edge` has controller PID 85760, root repo PID 85768 and exec session 24311; replacement `full-d1203-demonstrator-descriptor-editor-edge` has controller PID 85758, root repo PID 85766 and exec session 38576. Both use `repo cargo --store=shared --configuration=prototype --parallelism=1` with locked component manifest, exact `descriptor_is_fresh`, and separate owner/log/status directories under generated. `run-descriptor-editor-edge.py` marks success only for a zero exit, one exact named passing test and one reported source snapshot. `test-descriptor-editor-edge.py` passed its focused exact-name and nonzero test-count checks. At launch both awaited namespace capture; final snapshot source and outcomes remain pending.


The first Process replacement fell back to live source after `snapshot-base-lock-busy`; its exact controller was signaled and exited before a named test, with generated status `exit=1`, `namedTests=0`, `valid=false`. The controller now explicitly sets `SEMIO_SOURCE_SNAPSHOT_FRESH=1` and detects the fallback notice; its focused parser tests pass. No result from the live fallback is accepted.

Demonstrator sealed snapshot `880ac129f661` under `/Users/ueli/.l/3f08/s/repo-85766`. Its Editor manifest SHA-256 is `7e9fac78f6edce20059ac0fecbffe2d111120c30ef44fd390de3b39c8e61dbe8`, with the normal inferences dependency, and its Hub lock SHA-256 is `f4416f7b9f77a68791a63d9ad27f5a215cd8047646d451e45da5449821158ee5`, with the Editor edge. It is waiting for capacity.

The fresh-only Process retry `full-d1203-process-descriptor-v2-editor-edge` has controller PID 5139, repo PID 5142 and exec session 97044; its source capture started after the Demonstrator snapshot sealed. Its source identity and both terminal test results are pending.


The fresh-only Process retry sealed source `130f72a61735`; nested owner PID 8361 holds the reused `/Users/ueli/.l/3f08/s/repo-8` snapshot. Its frozen Editor manifest `7e9fac78f6edce20059ac0fecbffe2d111120c30ef44fd390de3b39c8e61dbe8` has the normal inference dependency, and its frozen Hub lock `f4416f7b9f77a68791a63d9ad27f5a215cd8047646d451e45da5449821158ee5` includes the Editor edge. Both new gates are live and terminal test outcomes are pending.
