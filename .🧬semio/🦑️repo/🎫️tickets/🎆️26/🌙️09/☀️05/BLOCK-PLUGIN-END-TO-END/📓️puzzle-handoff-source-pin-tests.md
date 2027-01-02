# Puzzle handoff source-pin verification

The build path verifies the Puzzle source manifest against the workspace before the four browser handoff checks and again before writing the handoff receipt. Promotion also verifies the source manifest before invoking the release gate. The source verifier and receipt matching are exercised directly; the subprocesses, signed-protocol prerequisite and browser build generation discovery are replaced with controlled fixtures. No browser or native build was launched.

`🧪️puzzle-handoff-source-pins.py` checks a valid source cut, changed source before the checks, changed source during them, and a missing manifest. The latter two do not produce a final handoff receipt. The promotion fixture in `🧪️puzzle-browser-artifact-receipts.py` supplies actual source files and manifests; it checks successful argument forwarding and that stale source stops promotion without changing the existing installed site.

- Four focused handoff cases passed: run `20270101T164225306Z-16894-fiyqjt`.
- Promotion case passed: run `20270101T164047810Z-10141-q7zvot`.
- Node.js crypto independently reproduced the neutral fixture source hashes and source-tree digest: run `20270101T164239883Z-17791-j88ura`.
- An earlier full fixture run `20270101T163820120Z-99786-jwf6fq` failed on stale Block fixture assumptions as well as the now-corrected promotion manifest. Block fixture updates are owned separately by the coordinating worker.

These tests establish the source-check ordering and failure behavior with controlled subprocess boundaries. They do not establish an actual mounted browser handoff or a native release build.
