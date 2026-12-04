# Actor Typegen Admission Audit

The authoritative target is `@semio-tech/framework-actor-rs:typegen`, defined in `🧰️framework/🔨️modules/🎭️actor/📦️packages/🦀️rust/📋️project.json`. It is cacheable source execution with `sourceInputObservation: freshness`; its output directory is `🧰️framework/🔨️modules/🎭️actor/🤖️generated/🎭️actor`. Default inputs include the generated-tree digest, actor Rust and selected TypeScript sources and shared globals.

The owner script invokes the `exports_typescript_bindings` test using `runAdmittedCargoCommandV1`, with `--locked`, the actor manifest, and shared Cargo store. Publication writes `🧰️framework/🔨️modules/🎭️actor/🤖️generated/🎭️actor/🟦️.ts`; that file exists, but neither its presence nor its generated header proves freshness for held revision f59ffa7ae365. No exact matching receipt was established in this audit. `preview-generated` uses a private Cargo store and would duplicate native work, not prove the pending target receipt.

At inspection `repo capacity status --lang=en` reported PID 52022 queued for 512 MB; `repo leases status --lang=en` showed no deadlock and memory admission waiting. The surrounding live workload holds Cargo orchestration grants, but this snapshot alone does not establish that PID 52022 is nested under a grant or that the 512 MB request is redundant. No sanctioned bypass or exact reusable receipt was identified. Continue the existing admitted request; do not launch a duplicate.

## Scheduler Follow-up

The managed `tool.log` advanced through graph inventory attempt 2 and then entered `door.script`; its tail now repeatedly reports scheduler lock and queue waits. `repo scheduler status --lang=en` explicitly showed `run @semio-tech/framework-actor-rs:typegen#6b8e69769a78@19f3f4c33308177d` queued at position 7, while two same-owner Cargo jobs were running. The scheduler policy limits each agent to two running jobs, regardless of class. No `framework-actor typegen export started` was observed, so generation has not been demonstrated. A separate PID 42238 graph-plan request awaited 6553 MB; its association with this now-queued typegen is not established by the snapshot. No exact matching cache receipt or sound alternative over the held inputs was found; retain the managed owner request and allow admission.

## Running Owner Attribution

At 2026-12-03 21:00 CET, the scheduler checkpoint attributed the two running jobs occupying this agent’s quota to PID 83708 in `/Users/ueli/.l/3f08/s/repo-4` and PID 84357 in `/Users/ueli/.l/3f08/s/repo-7`. Their process start times were 15:28:03 and 15:28:15; the Actor request PID 52022 started at 15:03:02 in the live workspace. Neither can be an ancestor of the Actor request. Both jobs had live scheduler heartbeats. PID 83708 held an active Cargo orchestration grant; PID 84357 was waiting for 1,579 MB of host capacity. The Actor job was queued second for scheduler admission.

The same host-capacity snapshot reported -6,302 MB spare, 8,168 MB swap and 12 waiters. An isolated scheduler could change the per-agent queue but cannot establish physical capacity for the subsequent Cargo work. No existing job was cancelled or duplicated.
