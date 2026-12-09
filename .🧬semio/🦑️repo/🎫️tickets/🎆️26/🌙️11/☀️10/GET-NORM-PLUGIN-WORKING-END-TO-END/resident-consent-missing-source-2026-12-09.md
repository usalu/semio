# Missing Resident Consent Source

The signed norm build fails because `🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs` is absent. The resident barrel, host composition, invocation planner, fleet ready sidecar and ready tests all depend on the missing consent gate. The adjacent consent probe and responsibility modules exist, but do not implement its exported blocked-gate contract.

Neither the Git index nor reachable Git history contains the missing path; searches of local source caches did not find its exported implementation, and `repo replica conflicts --json` lists no conflict for it.

Implemented a fresh bounded child read/write probe and the existing nested-access sample for every protected root. Denial, child failure and timeout refuse; no cached grant bypasses the checks. Faults use the sidecar schema and report the process executable while leaving the responsible identity unknown. Three focused tests pass, including Ajv validation of bilingual fault vectors and cancellation of a timed-out child. A live protected-root probe passed. The sidecar test now reaches a separate missing module, `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`, before its consent cases can run.
