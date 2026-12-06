# Play Release: Progress, Problems, Outlook and Speed (2026-12-05 17:40)

## Progress

- Attempt started 17:29. It is in its own disk collectors before the build (free disk rose from 8.5 to 14 GB). fseventsd is 6 MB (after your 10:42 reset); swap 5.6 of 6.1 GB.
- The previous run (12:53 to 16:38) was the furthest yet: all 14 prerequisite jobs ran, including all five browser WASM builds (flow, surface, editor, graph, puzzle). 3,935 units were compiled and 1,751 reused (871 from the fleet's remote cache). It stopped on a path-length refusal, now fixed.

## Expected finish

| Phase | Estimate |
|---|---|
| Collectors, snapshot, binding restart, lock batch, graph | 20–40 min |
| Prerequisite jobs (cached since today) | 30–60 min |
| Lean WASI pass 1 (16 roots) | 1.5–2.5 h |
| Pass 2 (31 roots, lean) and 26 isolated passes | 2–4 h |
| Verify, export, deploy copy | 30–60 min |

That puts a successful finish around 01:00–04:00 tonight if no new blocker appears. The WASI component passes have never completed on this host, so expect at least one more source or capacity issue there.

## Fixed since the 10:45 report

1. Uncommitted machine-state relocation (from another machine) sent every repo command to an empty `~/Library/Caches/semio/state/…`. The runner now pins the state directory, and the peer session's live fix keeps provisioned checkouts in place (tests pass). Stage `r` unifies the rule for every entry point (queued).
2. `deps-wasm` cache hit without its tool, so `wasm-bindgen 0.2.129` was missing. Reinstalled; cache-soundness follow-up recorded.
3. Stale declared outputs: `flow-wasm` declared `dist/wasm/release` but publishes to machine state. Outputs are now relative to a schema `outputRoot`; tests pass.
4. Paths over 256 under the build root (4 CAD files plus 115 fixtures). The CAD paths were shortened; Cargo build roots moved from `.cache/s/<id>` (50 chars) to `~/.l/<id>/c/<id>` (35 chars). A repo-wide scan finds 0 offenders (longest 245). `repo limits` and the land gate now refuse paths that can never build.
5. The peer session landed the land-walk, journal-driven land and consumption-oracle fixes earlier today.

Older fixes are in 📊️status-2026-12-05-0405.md and 📊️progress-and-speed-2026-12-05-1045.md.

## Anticipated

- First compiles of today's carved crates (Energy snapshot-state, WFC fill, procedural descriptor).
- Energy initialization and mutations peaks (8.2 GB and 7.7 GB) on a 16 GB host with swap near full.
- Disk: 14 GB free. The component passes forecast more; the 96 GB rust image is oversize and only retires when idle.
- fseventsd regrowth of about 1–2 GB per hour. The loop parks above 6 GB and needs another `sudo killall fseventsd`.
- Four `checkout-snapshot` tests fail on the live tree from a concurrent edit on another machine (not ours).

## Resource use

Memory is the binding constraint, not CPU. The release runs alone with 1–3 compiler jobs as the capacity broker allows. Agents are used for fixes in the gaps (about 25 agent runs today, up to 8 concurrent earlier). The peer sessions are paused or edit-only while the release runs, because parallel heavy work got everything killed this morning. The fleet contributes through the remote cache (871 reused units); builds cannot be offloaded (`repo fleet run` has no build operation).

## Long-term speed-ups (ranked)

1. **Fleet build offload with artefact return.** Releases should run on large workers, not 16 GB hosts.
2. **Bounded, resumable, shared graph planning.** Under about 2 GB, checkpointed per owner, one sealed graph per source digest reused fleet-wide.
3. **Content-addressed release jobs.** Skip prerequisite jobs whose exact inputs and toolchain are already published; declare every job output (today's `flow-wasm` and `deps-wasm` bugs both came from undeclared or stale outputs).
4. **One machine-state rule, schema-owned.** It is resolved once at entry and inherited by daemons and children, with an explicit per-machine declaration (stage `r`).
5. **Path budget enforced where it bites.** The limit is measured from the longest materialization root (done today); flatten deep fixture trees (`🔣️.before.json` layout) to regain headroom.
6. **fseventsd hygiene.** No-log volume for sandboxes and scratch (ticket opened), fewer full clones, per-client attribution.
7. **Stage-first workflow.** `stage lock`, `stage cargo` and the journal-driven `land` exist; make them the default, and stop half-applied live edits by agents.
8. **One heavy job per small host.** Coordinator queue across sessions and agents; accurate phase heartbeats (staged).
