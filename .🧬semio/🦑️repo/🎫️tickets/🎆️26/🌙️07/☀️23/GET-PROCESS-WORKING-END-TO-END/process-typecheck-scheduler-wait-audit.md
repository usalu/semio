# Process Typecheck Scheduler Wait Audit

Read-only bounded observation on 2026-12-03; no process was stopped, no build or test was started, and no scheduler or capacity setting was changed.

The `full-d1203-process-typecheck-space-fixed` owner PID 55751 is running the strict local typecheck; its result file is still empty. Its log shows the project graph answered and verified, then one stale task entered the scheduler queue. The current child PID 52022 is `repo run @semio-tech/framework-actor-rs:typegen`, with a live 512 MB `run` capacity grant, approximately 235 MB observed in the sampled status.

The authoritative `repo scheduler status --json` sampled at 1796315758621 names the typegen job `fd5ef9c5-a39e-4372-bac0-164801f79b48` at queue position 7, class compile, owned by agent `01a22f34-880d-70b3-9e40-606280ee6b6a`. The same owner has exactly two running compile jobs. The authored scheduler policy has `maxPerAgent: 2`; `decideTickV1` in `🏗️build/🗓️scheduler/🟦️.ts:163-171` excludes a queued job whenever its owner already has two running jobs. This explains typegen's present ineligibility despite its separate host capacity grant. Repeated lock heartbeat messages reflect brief scheduler-store contention and do not by themselves establish a stuck lock.

A read-only replay of the scheduler's checkpoint and journal identified the two running jobs' workspace roots; live process arguments mapped them as follows:

- Scheduler job `804ab404-f054-4a0c-8a0f-5c0be747b12c`, captured workspace `repo-5`: PID 86015, `repo cargo ... test -p semio-s-artifact-process-process3d-viewer --lib`; Cargo PID 54586. Its owned Viewer log continues to record native crate compilation and a 76 MB growth request waiting for host memory.
- Scheduler job `9070b83c-17d4-4d87-991a-c330d53219fb`, captured workspace `repo-4141`: PID 11579, `repo cargo ... test --locked ... robotic component ... descriptor_is_fresh --exact`; Cargo PID 96273. Its log shows native Rust crate compilation and ongoing heartbeats, though the latest compiler line was 91 log lines before its tail at inspection, so current active unit progress is not proved.

Both jobs are independent Rust Cargo test invocations in other captured workspaces, not descendants of the queued typegen; their named invocations do not request the TypeScript binding. The observed scheduler state and logs show ordinary owner-slot throttling behind these jobs, with additional host memory pressure affecting native progress, rather than a demonstrated parent/child admission cycle. No intervention is warranted from this evidence. A subsequent scheduler completion and typegen transition, or a separately evidenced wait edge from either Cargo job back to the typegen, would change that assessment.
