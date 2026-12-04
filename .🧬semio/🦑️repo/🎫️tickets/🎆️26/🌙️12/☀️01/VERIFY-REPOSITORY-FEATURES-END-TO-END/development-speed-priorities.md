# Development Speed Priorities

## 1. Make the fastest useful verification path a first-class repo target

Give every product surface three named checks through `repo`. A focused check compiles the owner and runs a small language-neutral fixture. A mounted check drives the real application entry point through its shared framework. An acceptance check runs the complete profile matrix against an exact published artifact. For XLSX, use one workbook witness across package inspection, mutation, Undo and Redo, Save and reopen. Keep an independent ZIP/XML or workbook reader in the acceptance path. Make the target own its test tools, pinned schema inputs, setup, and cleanup, so an agent can start from an empty test cache. Keep diagnostics that use a published prototype available under their own result scope.

Start with XLSX as the reference implementation and add the same contract to other artifact families. Track time to the first real assertion for a warm one-file change, a cold checkout, and a dependency change. Preserve explicit results by profile and supported entry point. For retained and cold variants that can produce the same workbook, record which production route the mounted check actually selected. Assert the route separately from the saved workbook and its history behavior.

## 2. Capture and cache the actual dependency closure

Use the existing manifest and compiler-input receipts to build a verified dependency cut. Include path dependencies, modules outside package directories, build inputs, generated schemas, toolchain, linker, profile and flags. Reuse a warm cut only when the workspace change stream proves its inputs are current. Fall back to an inventory scan when that evidence is incomplete. Add a regression for an unjournaled change to a transitive input outside its package directory.

Identify compilation units and final artifacts by content and canonical paths. Coalesce only identical operations in flight, publish successful units as they complete, and retain them across retries. A different byte or linker option must miss. In the current logs, the ZIP cold snapshot copied 178,915 files in 130.37 seconds. The mounted incremental snapshot copied 22 files and still scanned 178,916 in 58.14 seconds. An earlier managed ZIP run reported 661 units, including 197 local hits, 464 locally compiled units and no fleet hits or offloads. A separate Store run hit 382 of 391. Record misses by cause to distinguish path identity churn from real dependency rebuilds. Compare two equivalent source cuts on the same host and a compatible fleet worker before claiming a speedup.


In the inspected ZIP log, 27 of 28 English nearest-miss records listed the value-control contract among changed externs, and 17 listed retirement. The sampled mounted records also listed source and remap arguments and an obscured environment field. Start the controlled comparison at the first differing upstream unit. Capture its dependency-cut identity, recorded key fields, and compiled artifact digest before examining the downstream misses. Retain the identity of every extern and change path normalization only after equivalent inputs demonstrate a lane-dependent key difference. These records compare each miss with a nearest candidate and cannot on their own establish the cause.

## 3. Schedule by phase, memory, and user impact

Treat an already-running interactive editor differently from an admitted background build. Reserve measured headroom for the editor and dispatch expensive compiles only when they fit beside it. Preserve emergency protection and documented backfill. Pass the original verified capacity token through nested work, and resize it in place when the phase changes. Keep planning, code generation, unit compilation and final linking in separate measured resource classes.

The prior Office retry queued for roughly 45 minutes on a 4,096 MiB cold final-link estimate plus a 2,458 MiB safety margin. At the same time, a memory-pressure pause made the interactive server unreachable. Schedule the provenance-checked descriptor emitter as a reusable prerequisite on a worker that can actually fit the link. Reuse it automatically for its exact inputs. If no compatible fleet worker claims a run within a bounded interval, use the same local build entry point and report the fallback. Measure queue time, suspended time, retries, dev availability and per-phase peak RSS.

## 4. Give agents one machine-readable record per run

Emit the source and artifact digests, the exact target and test count, owner and runner identity, phase timings, capacity decisions, fleet placement, cache events, and terminal cause. Preserve intermediate stage results and host pause intervals. An agent should be able to tell if it should join, wait, repair a source diagnostic, retry after a transient pause, or replace a superseded source cut. Distinguish cancellation, lease loss, memory refusal, compile failure and test failure.

Use the same record for human status, agent coordination, and the dashboard. Add a single command to explain why an isolated target has been waiting and whether any previous stage is reusable. Measure duplicate runs, lost-runner retries, and time from failure to the first actionable diagnostic.

## 5. Reduce framework work repeated across artifact owners

Provide framework-owned drivers for source borrowing, bounded work, page publication, and cancellation and retirement. Keep format algorithms and application behavior with the artifact owner. Each reusable driver should have real integration laws and a neutral fixture with an independent oracle. The XLSX shared-string and TXT natural-save work both needed careful ownership through cancelled turns. Consolidating the lifecycle at a proven interface would reduce duplicate state-machine code and give agents a smaller test surface.

Keep the command descriptions, fixture inventory, and exact acceptance gates near each owner. Have agents hand off file ownership, evidence, and live run handles through the ticket. Take the baseline from the actual commands before setting latency targets. Review warm, cold, and fleet-fallback results after each step.

## Implementation order and release checks

| Order | Change | Evidence that the change works |
| --- | --- | --- |
| 1 | Publish an XLSX verification target and a reusable run record. Promote the existing workbook journey, independent package reader, and portable schema check into one owner-supported entry point. | Given the source digest, another agent can invoke the same target from an empty test cache and find the exact artifact digest, profile, assertion count, and elapsed time. The published prototype and the current source each have their own results. |
| 2 | Make snapshots and compiler artifacts reusable across independently started runs. Preserve logical source, output, and remap identities where the compiler output is relocatable. | Run ZIP and XLSX sequentially and concurrently from two sealed paths with equivalent inputs. Compare shared units by exact input identity and compile count. Change a transitive file outside a package, a meaningful environment value, and a linker flag in separate runs. Each change must invalidate the affected work. |
| 3 | Keep dev serving and verification admission visible. Expose one explanation for the queued or paused phase, its lease, and the next eligible worker. | With the dev editor open, run a native build, then repeat with the fleet observation unavailable. Record dev HTTP readiness, queue and pause time, and time to the first assertion. The same target and provenance apply on both placements. |
| 4 | Extract shared framework drivers after a second artifact proves the same lifecycle. | XLSX and TXT pass the same mounted laws for pause, resume, cancellation, retry, and publication. Each format still runs its own independent output check. |

Measure the median and p95 for time to the first focused assertion, warm edit to mounted result, and cold source cut to acceptance verdict. Break each sample into capture, queue, compile, link, and test time. Track repeated compiler units across runs, availability of the open editor, and the rate at which an agent can determine an actionable next step from the run record alone. Establish the baseline before setting numerical service targets.

## Keep the repo launcher available during framework changes

A live graph module briefly imported a missing sibling while the shared source tree was changing. An existing sealed checkout could still run the public `repo` interface for diagnostics, and the live launcher later recovered. Make this recovery a supported capability. Keep a small, versioned bootstrap and a last verified launcher generation. Validate the candidate import graph and its run-record schema before switching generations. If activation fails, retain the previous launcher for diagnostics and clearly report its generation. Commands that verify current product source still capture and report the requested current source digest. Smoke-test generation activation and rollback while a worker is running on its prior generation.

## Evidence and scope

The published-core Chromium replay completed Open, Edit, Save, and Reopen. It reported the served core digest and an independent package result. The portable schema validator matched the prior XML checker on 21 workbooks and 147 parts. That is sufficient to extract the verification harness and establish a baseline. Current-source native and browser acceptance remain separate checks. The ZIP and mounted XLSX native logs both reached compilation of the native schema engine from separately sealed paths. That justifies measuring cross-seal reuse and inspecting misses, pending a controlled equivalent-input run. The two logs alone cannot establish that their compiler inputs matched or that any proposed normalization is valid.

Supporting artifacts are [the workbook browser replay](xlsx-dev-workbook-round-trip.md), [portable schema validation](xlsx-portable-schema-validation.md), [the snapshot capture audit](snapshot-independent-capture.md), and [capacity observations](repo-capacity-speed-observation.md).
