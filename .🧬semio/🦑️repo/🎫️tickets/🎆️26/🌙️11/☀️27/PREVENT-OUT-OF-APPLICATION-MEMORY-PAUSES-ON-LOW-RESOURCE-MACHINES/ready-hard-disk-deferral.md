# Ready background Green work at a hard disk watermark

The host warden reported a hard byte watermark with approximately 16.8 GB physically free, 12.25 GB of sparse-image lookahead and a 14.50 GB hard threshold. Ready's stage-specific free-space estimate did not include that host lookahead. The observed Ready state lacked a completed `repo-mcp` row and its former Ready timestamp was older than the refresh freshness window, so the existing `refreshStage` predicate alone would not have covered the event.

Before a new automatic Green stage starts, Ready now checks the existing fresh validated warden state. An enabled enforcing hard host watermark defers that stage only when a managed installed generation, repo executable, marker and prior Ready evidence exist and no stage is already in flight. It reports a bilingual typed reason with the warden's host free and lookahead observations, rechecking cancellably each minute. A missing or stale warden state follows the existing disk checks. Initial bootstrap, active stages and manually requested installs are not intercepted.

The language-neutral decision fixture was checked against SQLite. Focused integration tests passed for the observed stale-ready shape, automatic recovery after the hard state clears, initial bootstrap, in-flight adoption and visible refusal during a still-ready refresh. The existing refusal catalogue test passed. No live process or build was started or stopped.

## Recovery after source regression

The schema refusal and neutral fixture remained, but the live Ready source had lost the decision and the stage wiring. The current source again reads the fresh validated host watermark and defers only a new Green stage when managed generation, executable, marker and prior Ready evidence exist. The existing one-minute cancellable poll reports the typed refusal. An already in-flight stage remains under its existing owner. The focused Bun test passed two tests and 18 assertions, including SQLite decision vectors, visible refusal during a still-ready refresh and a real readiness-loop hard-to-clear recovery.

The running Ready role was invoked from the live checkout through the registered Bun runtime, supervised as a separately restarted child of the agent. A future scoped child restart reads current source without restarting the agent or warden; any detached in-flight installer has separate custody. No process was signaled in this repair.

## Workspace refresh coverage

The same Ready hard-watermark decision now covers the automatic workspace build as well as Green stages. It runs only for a new stage after normal readiness selection, so an observed human or leased run and an already in-flight stage keep their existing behavior. The installed generation, executable, marker and prior Ready evidence are still required; an initial bootstrap and manual commands are unaffected. The previous Ready source wiring had disappeared again and was restored against the current shared file.

The focused Bun fixture passed 2 tests and 34 assertions. Its independent SQLite decision checks cover both workspace and Green, an in-flight owner, an initial bootstrap and recovery; the actual readiness loop covers each stage in stale and current refresh states and continues after the hard watermark clears. No daemon was signaled and no heavy build was run.

## Separate owner after repeated source replacement

The shared Ready hot file again lost its guard. The decision and validated watermark reader now live in `ready/disk-warden.ts`, with only import, port and stage wiring in the shared loop. The focused Bun test again passed 2 tests and 34 assertions. The tested Ready hot file hash was `b80a7976a992d3ecbcd4e2707bab5da48f74f846ee486f16faedaa08dacf0693`; the separate owner hash was `6cec27616a9c3f62f97819e0e99685f9336a75c6b58a7045df9cc02536efad20`.

Local held-stale records around 15:05:52 UTC show conflicting hot-file puts from several origins with different bases and heads. Their `publish-held` disposition establishes contention but does not identify which update replaced the guard. Splitting the owner reduces the shared write surface; the loop still requires its integration to remain present. No process or replica control was changed during this repair.

## Reconnected disk and memory admission

The live loop again lacked its disk-Warden helper import, port and stage check. The existing independent SQLite and actual-loop regression first failed because the stage started without a hard-watermark wait. Reconnected the fresh validated state reader and defer decision at the new-stage boundary for optional Green and workspace work only, requiring marker, installed repo and valid generation, prior readiness, no in-flight owner, and an enabled enforcing hard watermark. Existing stages, initial bootstrap and manual launches retain their paths. The loop retains the bilingual refusal while presenting an already-ready or degraded worker as ready. It reports measured host free bytes and the published hard threshold, rather than inventing a lookahead value when that value is not in the current state contract.

The low-memory timeout bypass had also recurred: `memoryOk` became true after the wait limit. The existing regression first reproduced a `native` stage launch with 900 MiB available; the decision now continues to require `memory.ok`, including under a Warden hold. Readiness source SHA-256 `3b8b6a4c650a2bb82d15914fbf04daf84e91ef11c509e72b430b329c307ca36a`; schema SHA-256 `756f95a6257f53fb7d980159c694f1da3e86e5df3d6a7e172a48869b7342717d`. The green/workspace SQLite and real-loop regression passed 2 tests, 34 assertions, covering stale and current refreshes and hard-to-clear recovery. The focused low-memory and refusal-catalogue tests passed 2 tests, 134 assertions, including both held and unheld wait limits. The existing wrapper disk suite passed 3 tests. No readiness process was activated or restarted; the currently running role predates this edit.
