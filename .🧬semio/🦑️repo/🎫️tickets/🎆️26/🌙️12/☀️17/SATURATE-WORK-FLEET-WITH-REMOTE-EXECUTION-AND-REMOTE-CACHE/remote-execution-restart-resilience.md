# Remote execution: restart resilience and infrastructure fallbacks

Code root RE = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/`.

## Findings
- Restart policy already was closure based (`RE/🛰️sidecar/🧮️closure`, content hashes, debounce). The scheduler follows the own rule (2 min quiet, 9 min max) for `RE/*` and the foreign rule (30 min quiet, 2 h max, 30 min minimum interval) for everything else it imports (`scope.foreign.scheduler` in `RE/🛰️sidecar/🧬️schema/🔣️.json`). The 1481 restarts predate that rule; no further tightening was needed.
- The journal (`RE/🗓️scheduler/📓️journal`), restore and worker re-registration with `resumed` tasks already existed. `restored 0, resumed 0` in the log is the idle case. What was missing: a restart still closed the listeners (about 1.3 s gap) and the new process could not run beside the old one.
- Pid 10503 is gone (it ended itself when a newer launcher took the record). The live scheduler launcher is 44245. Pid 10504 (PPID 1) is the cache launcher, left alone.

## Changes
1. Scheduler hand-over (zero gap): `sidecarHandsOverV1` now includes the scheduler. The successor binds the gRPC (http2) and worker ports with `reusePort` (new option in `📡️wire/🚪️grpc`, `🖥️server`), restores the journal, sends `listening`; the launcher then ends the old process. Workers re-register on `known:false` with their running tasks (adopted or resumed). The old process no longer writes the journal once a living successor wrote it (`schedulerJournalSupersededV1`, journal rows carry `writer`), and does not unpublish the endpoint after hand-over (`context.handedOver`). A failed successor leaves the old process serving (existing retry ladder). The first restart after landing this still is a plain restart, because the running process has the old code.
2. Failure cause (`RE/🚀️offload/🩺️failure`, schema `Failure.retry`): `classifyOffloadInfrastructureV1`: exit 137/-9/143/-15 or lost operation/silent/requeue means retry on another worker; 126/127 marks the worker unhealthy (memo `unhealthy`, 10 min, `markOffloadWorkerUnhealthyV1`) and retries elsewhere; everything else compiles locally. Up to 3 rounds. The failed worker travels as control property `semio-avoid` (never matched against workers); the scheduler adds those workers to the operation's `tried` set in `view()`. Retried rounds emit `offload-retried` events with English and German progress.
3. Pin: a failed pin whose reason is relocatable (no-idle-machine, no-compatible-worker, queue-timeout, infrastructure, remote-failed-local-redo) lifts the pin for the next round (queueing, pin machine avoided). `pin-failed` remains only for non-relocatable causes (policy refusal, missing inputs, path-dependent output, credential) or exhausted rounds. The recorder takes a `defer` hook so deferred outcomes are not counted.
4. Orphans: a launcher now ends an older live launcher of the same record after a 30 s grace (`orphanGraceMilliseconds`) with a bilingual log line.

## Tests
- `RE/🚀️offload/🧪️tests/infrastructure-retry.test.ts` + `.json` (cases, Ajv schema check as third-party validation): 23 pass.
- `RE/🗓️scheduler/🧪️tests/journal-handover.test.ts`: pass.
- `RE/🛰️sidecar/🧪️tests/🤝️handover/🟦️.ts` updated for the scheduler: pass; launcher-handover pass; existing offload and scheduler suites pass (54 and 38).
- Not covered by an automated test: scheduler `semio-avoid` placement end to end and the orphan reap (needs a live launcher pair). `repo typecheck` could not complete (other agents' half-written modules, 20+ min); bun loads and runs all touched modules.

## Live verification
See the section below, appended after the scheduler restarted onto this code.

At 15:46:55Z the scheduler restarted for a code change by hand-over: successor pid 72290 listened after 0.5 s ("successor listens, the old process drains") and 9 workers re-registered within 0.4 s (15:46:56.65 to .81Z); no gap, no worker left. A further restart at 15:56:27Z (started onto the new code) was followed by `repo remote-execution status` listing 8 registered workers (including g1-server). The scheduler counters still show restored 0 / resumed 0 because no operation was in flight at either restart.
