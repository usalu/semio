# 🧾️ Compiles still owed

Places that are whole by reading and not compiled yet. A line goes only when a real compile is green, with its time and worker.
Not on g1-m14, m15, m16, m17, m21 (coordinating session, 1 January 2027).

| Crate | Whole by reading since | Whose change | Who compiles | State |
|---|---|---|---|---|
| semio-plugin, lib | 1 Jan, 19:31; remote-exec's kept copy is of 19:46 | g1-m18, g1-m01, g1-m21 | remote-exec, first in its row | waits for a free worker |
| semio-framework-mesh-engine, lib | 1 Jan, 18:53 | g1-m21, nine new files brought by us | remote-exec, as a part of tessellation | waits for a free worker |
| semio-framework-3d-brep-tessellation, lib | 1 Jan, 18:53 | g1-m21, g1-m01 | remote-exec | waits for a free worker |
| mesh engine, its new tests | 1 Jan, 18:53 | g1-m21 | asked of remote-exec | open |
| semio-renderer-wgpu-program-bridge and -program-exchange, lib, WITH program-exchange-joined-for-m18-m21-stage (bbcb7256) | copy of 1 Jan, 20:32 | g1-m18, g1-m21, joined by us | remote-exec, second behind semio-plugin | waits for a free worker |

The bridge stands on semio-plugin of 20:32, not on the copy of 19:46. If the plugin is red, the bridge job says nothing about the join.

## Result 1, 1 January 23:27 to 23:35 (g1-m10, copy of 19:45:50 to 19:46:49): semio-plugin RED, not reached itself
semio-plugin-decl-app, completion-and-owned-context/.rs lines 443 and 449: no `capture_quote`, no `capture` for `CapturedPayloadJsonSource`. Both functions on live since 21:29, so probably mended; not compiled. A new try needs publication-turn/.rs (g1-m01), staged-seed-owner.rs and issued.rs with issued-tests.rs (g1-m18).
The bridge is taken out; to be checked on live's own text, without program-exchange-joined-for-m18-m21, which is VOID (g1-m18 solved it, 21fabac2). Nine more files of g1-m18 absent there. Proposed: semio-framework-job alone (g1-m10's 510a4fe0 over g1-m01's text).

## Result 2, 1 January 23:51 (g1-m10, copy of 20:34:10 to 20:34:40): GREEN
semio-framework-3d-brep-tessellation, library only, no error; compiled anew with it: mesh-engine, mesh-model, mesh-component-references. mesh-engine's files are the same on live at 23:51. Tests not run.
Queued: semio-framework-job, library, then its tests if green (copy of 23:50:36, with g1-m10's 510a4fe0). Tests need g1-m07 or g1-m18 (g1-m10's build agent is older).
Waits: the bridge, until g1-m18's files are there (ring remote-exec); semio-plugin, until publication-turn and issued.rs are there too.
Known and harmless for the library: child-plan.rs and quote.rs of 🌱️value, tests only, both g1-m01.

## Result 3, 1 January 23:59 (g1-m10, folder of 1 January 06:22)
GREEN: semio-s-plugin-energy-engine-geometry, library. RED: semio-acoustic-simulation, `room_frequency` absent in the OLD copy (on live since 09:28). Live now: by reading it cannot compile either, src/room_obj.rs is only on g1-m21 (talk page).
DROPPED 2 January 00:03: norm-58 and stage-2 with measure-test; live has other texts at their places. Asked instead on live's copy of 23:50, no stage: semio-session (B-Rep) and process3d measure-records.
VOID as laid: three-mends-below-the-hub-stage, norm-deferred-work-has-its-framework-half-stage, norm-deferred-work-only-stage. Norm: lay its job half afresh on live's job module (13 files of job changed), ask g1-m08's author or the coordinating session as in norm-landing-decision-2027-01-01.md, then a new compile.

## Result 4, 2 January 00:01 (g1-m10, live's copy of 23:50:36 to 23:50:44): GREEN
semio-framework-job, library, compiled freshly, with g1-m10's 510a4fe0 from the wave. The crates that use it are not checked against it. Library tests wait for g1-m07 or g1-m18.

## Result 5, 2 January 00:08: semio-framework-job's library tests: 44 passed, 1 ignored, 1 RED
a_failed_construction_names_its_owner_demand_and_cause (🏭️construction/🧪️tests line 654): the message lost "refused construction". File and test unchanged since 29 December. To settle it remote-exec runs this one test with g1-m01's 9a264e7c (before the wave). Red again: older cause, find the author; green: to g1-m10 and g1-m01.
measure-records of process3d: cannot go, the workspace's lock is out of date (ca8c5459 on all Macs).

## Result 6, 2 January 00:36: the red test is OLDER than the wave
With g1-m01's 9a264e7c instead of g1-m10's text: same single red, 44 passed. Read: 🏭️construction/.rs line 90 keeps only the kind of a child's refusal and writes "native receiving refusal"; the test at line 654 wants the child's own words. Not a loading or compile fault. Morning: one entry to the author of the construction (low weight).
Under way since 00:35:07: semio-framework-3d-brep-engine-session.

## Result 7, 2 January 00:46
B-Rep session: not reached; semio-framework-replication-local-interaction was red in the copy of 00:04 (root/update line 187), mended on live at 00:19, not compiled; fresh copy of 00:39 waits.
mesh-model's library tests do not compile on live: the manifest lacks semio-framework-value with features = ["testkit"] under [dev-dependencies]. remote-exec tries the line in its copy.

## Result 8, 2 January 00:56 (copy of 00:38:56 to 00:39:31): RED, AND ON LIVE
semio-framework-3d-brep-solid-transaction, E0004, 📍️solid-distance/.rs line 11: no case for SolidProvenance::MultiBore (g1-m21, 1 January 10:22). All above it is red, for everybody. GREEN in the same run: replication-local-interaction. Trial with the refusing line waits in remote-exec's copy.

## Result 9, 2 January 01:01 (copy of 00:46): the testkit line works
mesh-model's tests compile and run; preview-staging and preview-flatten 7 of 7 green; OBJ suite 5 of 5. Three RED of their own (tests of 20, decoder of 27 December, so something below changed): canonical decoder preserves_mesh16 (line 24), keeps_failed_picking_source (line 30), mesh-engine authored_polygon_json (line 28, "receipt exceeds caller grant"). With job's one: four tests about grants, receipts and refusals; one cause possible, not known. Nine more were red only for the absent capsule_J.glb in the copy; run again.

## Result 10, 2 January 01:05: GREEN with the one line
semio-framework-3d-brep-engine-session and all of brep below it (solid-transaction, native-registry), libraries, copy of 00:38:56 plus exactly the text of multi-bore-distance-refuses-stage (3d05d649, same bytes). Tests, and crates outside brep that use the session, not run.

## Result 11, 2 January 01:14 (copy of 00:46, with capsule_J.glb): CORRECTS result 9
mesh-engine library tests: 24 passed, 3 RED, all in the polygon source parser: authored_polygon_json (ownership line 28) and polygon_source_parser_shares_indexed_fixture (round-trip line 112), both "mesh original parser/projection receipt exceeds caller grant"; neutral_polygon_io_preserves_original_parser_on_short_grants (ownership line 16). mesh-model: 8 passed, 2 red as before.
SIX red in all (mesh-engine 3, mesh-model 2, job 1). Start: 🚪️io/📝️text/🧵️polygon-source/.rs lines 125, 126, where NativeDecodeControl of value is resumed.

## Result 12, 2 January about 01:30 (copy of 01:08:09 to 01:08:43)
semio-framework-value, library tests: GREEN, 3 tests. mesh-engine's suites with the asset: 27 of 27, 5 of 5; the testkit stage has nothing open.
LIBRARY TESTS THAT DO NOT COMPILE (the libraries do): semio-framework-value-retained-work, 20 errors in 📋️list/🔗️persistent/🎟️work/🧪️tests/.rs (crate::effect, wallet absent; slot() wants an effect), unchanged since 20 December; semio-framework-value-call, 7 errors in ♻️retirement/📦️call/🧪️tests/.rs (arguments). The other seven crates run next without these two; one list follows.
MORNING: find the authors of both tests and of the changed functions; to mend, not to remove.
