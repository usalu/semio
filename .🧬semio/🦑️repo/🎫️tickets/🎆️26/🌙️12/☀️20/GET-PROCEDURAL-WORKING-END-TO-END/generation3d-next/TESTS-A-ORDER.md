# ⏱️ Stack A native tests: order beside the component build (23 Dec)

Commands and counts are the `T` entries of `TESTS-A.md`; compiling is already covered by the check. Counts are lower bounds (`async_test` and `history_edit_acceptance_law!` tests are not counted), and 413 added a few refusal tests to generation3d geometry-service and brep evaluation.

1. **T26 first** (brep extension, ≥197): the flow operators themselves, staged, planes, paths, selection, slicing, holes, fallback to the direct kernel. It proves the most about the new operators.
2. Then smallest first:

T18 (1) → T19 (2) → T25 (2) → T5 (3) → T9 (6) → T11 (7) → T6 (9) → T7 (10) → T8 (10) → T22 (11) → T10 (16) → T16 (17) → T17 (18) → T21 (21) → T4 (27) → T12 (29) → T20 (44) → T23 (48) → T13 (61) → T14 (113) → T15 (115) → T2 (192) → T24 (195) → T3 (480) → T1 (525)

Read with care: T1 (525) is the engine under T26, so if T26 fails inside the kernel run T1 next; T24, T21 and T15 are the generation3d half. T23 carries the two 2D `svg-file` tests that `14-notes.md` expects to fail. Grant failures in retained brep tests are a quote problem first (`GRANTS.md`).
