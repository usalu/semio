# 🤝️ Handing whole Cargo runs to workers (design, 27 December, about 05:20 CET)

Owner: remote-cache-exec. Approved by the main session with the additions below; not built yet.

## 0. The facts it starts from

Measured from the run records of the hub, last 24 h (`hub-cargo-runs.py`):

| What | Runs | Result |
| --- | --- | --- |
| `repo fleet run ... cargo check, build, carried` | 73 | none ended with exit 0; at least one ran on a worker and returned real compile errors |
| `repo stage cargo ... check` on the hub | 20 | 1,771 minutes together, longest 339 minutes, 1 with exit 0 |
| `repo stage cargo ... test` on the hub | 6 | 64 minutes |

**This corrects my earlier statement that only 2 whole checks were sent.** The register I had read is incomplete. Workers are asked; they do not take the work.

Why the 73 failed: `fleet-cargo-baseline.md`. In short: 29 without the `cargo` capability, 25 not ready for another reason (stage-held 10, working 6, promoting 3, catching up 3, behind 2, not serving 1), 8 memory, 1 verdict (a compile error), 10 other. They are 39 jobs; many were tried on several workers.

So the handover alone brings nothing. It needs ready workers (`common-batch-7`, worker-readiness).

What exists already: `repo fleet run cargo carried` sends a source folder by content, and runs check, build or test in it. Measured on 23 and 24 December: 197,128 files, 1.9 GB; first upload 1 min 50 s to 6 min; preparing the worker 20 to 40 s; one check with 623 crates 9 min 11 s of Cargo, 24 min with its waits for memory.

`repo cargo` is native Rust. Changing it needs a new native install, which is on hold by the user. `repo stage cargo` is TypeScript and is not affected.

## 1. Which commands hand over

| Step | Command | Handover |
| --- | --- | --- |
| 1 | `repo stage cargo <stage> -- check, clippy, build, test` | yes. It is most of the measured hub time, its source is frozen, and it needs no native install |
| 2 | Rust gates of a landing | later, together with fast-landings; they have a route of their own |
| 3 | `repo cargo` of agents on the hub | prepared only, until the user releases the native hold. How much time it takes on the hub is not measured |

Stays on the hub: a run at a terminal with a person; `--hold`, `--capture`, `--store=isolated`, `--fresh-lane`; `run`, `metadata`, `fetch`; a build whose native program is needed here afterwards; tests that need a screen, a local service or files outside the source.

Switch: `--where=auto|fleet|hub`. `auto` becomes the default for agents only after the proof in section 7.

Missing in the carried operation today: `clippy`, `--workspace`, `--features`, `--keep-going` as a choice, more than one test filter.

## 2. Exactly the caller's source

- The source is the stage overlay, never "what has replicated". Every file is listed with path, SHA-256 and size; the digest of that list names the source. The worker checks the SHA-256 of every file it writes and removes everything the list does not name.
- The result names the digest, the compiler version and the lock file digest. The caller compares them with its own before it accepts any verdict. A difference is a fault, not a result.
- To solve: the live tree holds 13.5 GB, the operation takes 8.6 GB. I propose a declared list of folders that no crate reads (map data, media), not a computed selection: a file missing by mistake would look like a compile error. As a guard, a failed run that names a missing file is repeated on the hub.
- To solve: links are refused today (`CLAUDE.md` is one). They must be carried as links that stay inside the source.
- To check: blocker `g1-m14-677` reports build folders that mixed crates of two sources. Before any verdict counts, the build folder must belong to one source line, or units must come only from the unit cache.

## 3. What comes back

- Messages while it runs, about 1 s late (400 ms to send, 600 ms to ask). Paths are shown as the caller's paths.
- The exit code of Cargo, and the full log by digest. The live stream ends at 64 MB, the log does not.
- Compiled units go to the shared cache under the normal keys. A later build on the hub finds them there. Nothing is copied into the hub's target folder.

## 4. Cancel, lost worker, no room

- Ctrl-C ends the process tree on the worker (exists).
- Placement gets 60 s in total. Every 10 s one line says what it waits for.
- Lost worker: once on another worker, then on the hub.
- A refusal by the state of a worker (promoting, catching up, stage-held, no capability) moves on to the next worker and is never a verdict on the source.
- Fallback to the hub prints one line with the reason, for example "runs here: 13 workers, 0 ready for cargo, 3 without memory". It still passes the hub's own admission. While the run waits there and has not started, it keeps asking for a worker and moves over when one is ready. Never two runs of one request at the same time.
- One log line per run: worker or hub, reason, seconds waited.
- A compile error is a result and is never repeated.

## 5. Fairness

- Today each process picks its worker alone, so several agents can choose the same one, and each worker has one source lane.
- The scheduler places the run, not the caller. It prefers the worker that already holds the most similar source, but only if it is free.
- One requester gets at most (ready workers / active requesters) runs, at least one. Landings come first.
- One lane per worker stays. Two Cargo runs on 16 GB would only wait for each other.

## 6. Memory

- The request uses the recorded peak of the same project and packages, else 3,072 MB (`cargo-need-stage`). Floor, ledger and guard stay as they are.
- Units of a carried run compile only on that worker today. With 2 to 4 GB of room that is one or two at a time, so one run may take longer than on an idle hub. The gain is that several run side by side and the hub stays free. Not measured.

## 7. Proof before `auto`

1. One real staged check, same digest, on the hub and on a worker: same exit code and same set of messages. Both times are reported.
2. A stage with a deliberate error: the same error comes back.
3. A changed file during the upload: refused.
4. Worker agent stopped during the run, no worker free, Ctrl-C: each ends as in section 4.
5. Four requests at once: four workers.

Success means: at least 80 % of the staged checks of a day run on workers, and no verdict differs.

## 8. Steps

| Stage | Content | Needs |
| --- | --- | --- |
| A | source: links, declared exclusions, digest in the result, lane check | nothing |
| B | `stage cargo --where=fleet`, missing Cargo words, fallback, messages | A |
| C | placement and fairness in the scheduler, then `auto` | B, the proof, ready workers |

## Decided by the main session (27 December)

1. `repo stage cargo` alone first; the native part of `repo cargo` stays a design.
2. Back to the hub at once when no worker is ready, under its normal admission.
3. No gain is claimed before the baseline table is measured again with `common-batch-7` live.

## Expectation for the measurements (from worker-readiness, 27 December)

- The 29 refusals of m07, m15 and m21 will probably remain with `common-batch-7`. A worker withholds `cargo` and `run` once its readiness stage `workspace` has failed three times, and that rule is the same there. All three were past that limit in both bursts. The failures come from the graph service, memory and deadlines, not from Cargo.
- Worker-readiness builds two stages: `ready-true-cause-stage` (a run that only lacked memory is no failure) and a second one in which a direct Cargo probe decides about `cargo`.
- Stage-held and working (16) should improve with `common-batch-7`: read from the code, not measured. Catching up and behind (5) are not solved by readiness.
- So the table is measured twice: after `common-batch-7` and after the second readiness stage.
