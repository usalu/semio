# Worker activity and coverage

The running dashboard and Work terminal view share one Rust kernel. Web, terminal, CLI, Swift and Kotlin projections consume dated observations. A worker heartbeat establishes reachability. Process coverage is separate. A missing, incomplete or expired observation cannot establish an idle machine.

## Signals

- The local sampler combines scoped compiler and server processes, explicit harness invocations, active Codex turn markers, daemon jobs and dashboard-launched jobs. Dashboard prompts are reconciled on read. Exited children are reaped. Task reports exclude commands, arguments and raw prompt bodies.
- The host sidecar publishes worker-activity.json independently of inventory. The replica owns activity.json. During development the first reporter briefly wrote to that name on this host. The collision was fixed and native replica progress was confirmed again.
- The codebase service joins manifests, committed per-origin edit journals, worker rosters, build pools and inventory. Project evidence refreshes in the background on the web service. Missing evidence can fill in after the first response. The scan covers recent changes for three minutes. A journal proves a recent change, not continuing keyboard activity.
- Compiler names resolve through the dependency catalog, including unique Rust crate aliases and scoped workspace package IDs. The DAG receives the observed running state. Waiting, paused and read-only replica stages do not count as running tasks.
- Worker details distinguish process IDs, tools, task identifiers, source and timestamps when available. An open interactive harness alone cannot establish that a prompt is running. Windows collection is partial. Editors outside the observed lifecycles, long quiet turns, short processes between samples and shell-only edits that never reach a publisher can be absent.

## Acceptance checks

All 104 Rust library tests, five Node sidecar tests, web projection and Chromium checks, and fullscreen PTY checks passed. The two-instance authenticated test verified prompt launch, peer state, roster, CLI visibility, completion and privacy. An isolated store exercised fresh, expired and wrong-origin evidence. It verified that the actual dashboard crate resolved to the scoped package and appeared as running in the DAG. Mobile client checks are documented in [client verification](worker-activity-clients.md).

Live checks observed 23 workers, 5,840 projects and 5,455 crate mappings. A warm CLI response contained 47 recent worker-package edit observations. Counts change with time. Chromium opened the live worker inspector. The store had 19 recent host heartbeats but only one worker published the new process report. The remaining workers do not supply complete harness or process coverage. Existing journals, build records and replica progress provide independent evidence on some of them.

## Rollout boundary

The local replica reported sync disabled, read-only retirement and an old publish head. The fleet mesh can reach peers but lacks a host-reporter-only deployment verb. Restarting unrelated replica services would not deliver unpublished source. Enabling sync here would change the shared worktree's replication policy. Neither action was performed. Completion requires the reporter sources to reach active publishing checkouts and their supervisors to load them. Verify using verify-report-coverage.py and verify-live-activity.py from the workspace root. Neither script writes account data or prompt contents.
