# The landings of 1 January, and what each one makes the fleet compute again

Asked at 04:53 with lean-builds' `shared-closures-of-a-stage.ts` (one call for all, 98 s).

**Why it matters.** Every stored result of a Rust project names the files of our build tool (`cargo-command`). When one of them changes, the pools of a running wave take the result for stale and compute it again (seen by lean-builds in 15 of 22 results). Whether a whole read of the graph refuses them too is not shown. So stages that touch them belong close together, best while no big wave runs.

| Stage | Touches the inputs of all 4,349 Rust projects | Restarts pools |
|---|---|---|
| `gate-reads-without-the-test-runner`, step 2 (cure of `repo run`) | yes, 2 files | yes |
| `gate-rest-2`, steps 1 and 2 | yes, 5 files | probably |
| `a-clearing-detaches-its-own-image`, step 2 | yes, 1 file | not known |
| `runtime-entries-name-their-store` | yes, 10 files | not known |
| `a-mac-with-unsent-work-pulls-no-graph` | no | yes |
| `lanes-6`, steps 1 and 2 | no | not known |
| `a-held-stage-keeps-the-retry-limit`, `a-worker-keeps-what-it-offered`, `a-past-failure-is-no-fault-of-today`, `a-taking-over-says-it-got-no-memory`, `a-serving-verdict-tells-no-labels` | no | not known |

**Order that follows from it** (proposal, the coordinating session decides):
1. the cure of `repo run`, step 2
2. `gate-rest-2` and the clearing stage directly after each other, `a-mac-with-unsent-work-pulls-no-graph` with the one that restarts the pools anyway
3. the lanes and the readiness stages at any time, they cost the graph nothing
4. `runtime-entries-name-their-store` alone, with the graph pair if that gets its yes, at a time without a big wave

Every stage keeps its own watch where it touches what serves; "directly after each other" means after the watch of the one before.

## Decided by the coordinating session, 04:58

- lean-builds' whole graph read has the hub next, also by day above load 24: it brings back `repo run`, `affected` and `test`.
- Until the graph is whole, nothing that touches shared closures lands, except what brings back a broken command.
- Afterwards ONE round: `gate-rest-2`, the lanes, the clearing stage, `a-mac-with-unsent-work-pulls-no-graph`.
- The papers of the gate's rest may run beside the read until 07:00 if the night rule allows; from 07:00 they rest (`~/.local/share/semio/hub-rest`).
- The switch of the change sets: afternoon or evening.
