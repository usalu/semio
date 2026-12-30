# Canonical case diagnostics

Run 20261230T082728766Z-17873-m91nq9 used snapshot sha256:590de3e32646. House-weather passed all 14 outcomes with 7/7 parity. Daily-climate did not execute: the case contract rejected a generated __pycache__ directory. It has since been removed; manual Python invocations need -B.

The repository-owned results at .cache/b/o/m/tests/e2885f2bbe3d7a8b08e328b9/6a094e570a1afbc1/reports/latest/📤️results.jsonl identify one underlying house-context failure, duplicated for subject and oracle: context-projections asserted marker C must clear pv-fan-0 for corner-football-house at the snapshot test line 297. The other ten outcomes report OriginalAdmissionClosed after that first assertion; they are not ten independent product failures. Their parity entries compare absent output and do not establish success.

Current shared source passes context-projections subject and independent Three.js oracle under bounded repo tools exec (run 20261230T083600798Z-3265-m6qm8a). The snapshot failure is therefore stale relative to the live worktree. No case registration was changed and no heavy suite was rerun.

Climate retry 20261230T083445581Z-89522-7tqduy: all seven TypeScript subjects and four existing Python oracles passed, while sun, places and shelter-and-snow had no registered Python oracle handler. The three registrations now compute independent NumPy/SciPy properties; original TypeScript SunCalc, d3-geo and shelter assertions remain. After sharing the NumPy/SciPy snow reference helper, direct Python -B and TypeScript projections matched for all seven scenarios (20261230T084546988Z-4257-gcxv3c and 20261230T084546990Z-4258-62oinn). A canonical post-refactor test-file run remains for the coordinator.
