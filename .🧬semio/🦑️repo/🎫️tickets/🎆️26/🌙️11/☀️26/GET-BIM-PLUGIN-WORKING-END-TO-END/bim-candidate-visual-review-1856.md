# Explicit candidate visual review

After independently inspecting each actual screenshot against its prompt, provide a physical JSON file beneath the ticket generated directory with exactly `{"reviewer":"…","approvals":[…]}`. Each approval is the reviewed checklist row with `group`, `check`, `screenshot`, `sha256` and explicit `result: "pass"`. The command does not create or infer approvals. Hash the exact approval file and invoke:

`SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/bim-candidate-visual-review.ts REVIEW_PATH REVIEW_PIN APPROVALS_PATH APPROVALS_PIN`

Both input paths must be absolute and normalized; the input files and browser proof must be physical descendants of the generated directory. The command verifies the exact pending marker, browser proof, sealed candidate, reports and screenshots with the existing visual authoring verifier. It exclusively publishes a deterministic receipt keyed by the two input pins, rechecks evidence, and returns `{path,pin}`; rerunning identical inputs reuses only identical bytes. That result is the visual pointer for promotion.

A genuine compact candidate fixture, complete synthetic visual inventory and the actual CLI exercised success, idempotency, invalid pins and paths, changed browser identity, incomplete/extra approval data, screenshot tampering and cancellation. The visual CLI, authoring and verdict suite passed 7 tests in `20261230T185633582Z-64741-973nw6`. These approvals and screenshots are synthetic; no real visual verdict was created. No enrolled suite, promotion or orchestration file changed.
