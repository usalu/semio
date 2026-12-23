# 💼️ Spawned jobs on the open document

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`, `PLUGIN/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## How jobs run today

| Host | Instance | Who drives a `SpawnJob` |
|---|---|---|
| Shard loop (`PLUGIN/🖥️host/🧵️shard`) | plain interpreter or wasmtime instance | host calls `start-job`/`step-job`, then delivers `Event::JobCompleted` |
| Browser and wgpu shells | jco or wgpu plugin bridge | same contract, host-side job ledger |
| Cold relay (`GuestRelayColdController`) | fresh "original core" instance, one job, closed afterwards | host runs AdmitActor → AdmitInput → Start → Step → Read → Ack → CloseJobs → CloseActor, each with journaled receipt and header return |
| Gateway editor (`MCP/.../🔁️native-poll`) | resident "original core" instance, poll session | nobody: `💼️spawned-jobs` calls `start_job_funded`, which the interpreter refuses on an original core |

## Options

| Option | New machinery | Verdict |
|---|---|---|
| (a) resident-instance job driver in the poll session, built on the cold controller | the controller assumes a fresh actor (it admits and closes it), so admission, input unit, six scalar export kinds, journals, header returns, output home, retirement and the failure route must be rebuilt inside the poll session, the most intricate host code | rejected: largest amount of new code, second protocol driver |
| (b) the reactor steps the job it spawned inside its own poll turns | one event, a small reactor pump over the existing `💼️jobs` registry (`abi::start`/`step`/`cancel`), no new export, no new host protocol | **chosen** |
| (c) open editor instances like the shard loop | replace the poll session by plain `execute_turn` | rejected: gives up the original-source accounting and rewrites the whole gateway channel that others are working in |

## Decision (b)

The guest cannot drive its own job today (the live-cleanup pump is not a job), so this is a guest change and needs the plugin wave.

- New kernel event `RunJob { job, kind, input }`. A host that cannot cross the job exports on an instance answers `Effect::SpawnJob` with it. Every kind goes the same way; history verbs are not special.
- The reactor keeps a queue of such jobs, one running at a time, and steps it in each turn under the turn's own context and grant; the turn reports more work while the queue is not empty.
- Done or failed, the job ends in the same `job_completed_event` as a host-run job, so results are committed like any other edit.
- Cancellation and wall budget: the host sends `JobCompleted { job, Err }`; the reactor cancels the running job and settles it with that fault. A queued job is dropped the same way. Nothing is abandoned silently.
- The shard loop and the shells keep driving the job exports.

## Rules of a handed-back job

- **Fair turns.** Each turn takes one job step before its event and commands, and afterwards a slice only when no command is in the turn: at most half of the remaining fuel and retained items, 4 ms, and only while steps make progress.
- **Document revision.** A framework-reserved job records the document's content revision at spawn (its permit's base revision). If it differs when the result arrives, nothing is committed and the guest publishes `interactive-job.stale-document`. This holds for every host, job exports included. Jobs a plugin spawns itself with `host.spawn_job` are not covered; only fem 3d does that, with its own run identity.
- **Same source.** Steps run under the resident actor's source; the poll session fixes operation, generation and absolute deadline at open.
- **Stop.** Cancel or wall budget: the gateway sends `JobCompleted { job, Err }`, keeps turning under a detached scope until the guest is idle, then answers the cancel or budget fault. A guest that does not close within 30 s is discarded with `guest.job-unrunnable`.

## One path for all hosts

The shard loop and the browser and wgpu shells could use `RunJob` too: it works for any instance that serves poll turns, and they would drop their job ledgers. Not done: they cross the job exports, which run jobs off the turn (parallel to commands, on other workers for `placement`), and `RunJob` runs them inside the actor's turns. Moving them is a separate decision; until then there are two ways, with the same job registry, the same `JobCompleted` door and the same stale-document rule.

## Protocol version

`Event::RunJob` ships with the app channel step 26 → 27 made by the performance work; nothing else is bumped.

## Long calls (job handle)

`action_invoke`, `history_apply` and `view_apply` run on a worker thread under the request's own cancellation and progress. One that is not done after 20 s, and is not waiting for a human, answers `{status: "RUNNING", jobHandle, tool}`; `job_get` reads the answer, `job_cancel` stops the call, which withdraws the guest job between turns. Staged in `job-handle.py`, verified and applied to the live tree by `handle-check.sh`.

## Job progress

Not built. The only kinds that reach a resident instance today are the reserved tool job and fem's visual solve, and neither reports progress bytes (`JobStep::Running(None)`); the builtin two-phase kinds that do are never spawned there. A wire design would have no producer. A deferred call shows that it is running, not how far it is.

## Jobs a plugin spawns itself

Only fem 2d/3d (`semio.fem*.mounted-live-visual`). Their results are view state keyed by the render revision (`surface_source_matches`) and never write the document, so a stale result is not shown and cannot be applied. No change.

## Native test with a real component

`history_verbs_run_as_guest_jobs_on_a_real_document` (artifact-history laws, ignored without the built `note` component): every history verb as a guest job plus a cancelled one. `jobs-check.sh` runs it against the note model it builds.
