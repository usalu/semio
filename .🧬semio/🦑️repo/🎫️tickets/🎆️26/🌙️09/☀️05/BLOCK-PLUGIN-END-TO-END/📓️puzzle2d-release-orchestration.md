# Puzzle2D release orchestration

The managed Puzzle producer builds 2D, 3D and 5D. The new handoff reads each producer generation, verifies the linked guest and complete browser roster, exercises the mounted 2D scenario, and rechecks the rosters after all handoffs. Its receipt records the exact consumer paths and digests. Promotion validates that receipt, passes every candidate and digest to the strict release gate, which runs the 2D scenario and rechecks the same browser bytes before installation.

The explicit older strict-gate invocation remains compatible with its independent 2D smoke witness; it does not gain the new three-artifact pin. The separate active qualifier should be requalified with the new producer before relying on this stronger gate. The default generation reader remains two-owner for that older watcher; new three-owner paths request all variants explicitly.

Focused validation: `repo tools exec --light python -- -B .../🧪️puzzle-browser-artifact-receipts.py` passed 11 tests, including three-owner generation checks, changed 2D bytes, and mocked promotion argument propagation and strict-gate scenario scheduling. No builds, browser tests, or watches were started. The mounted scenario and full publication remain pending the managed run.
