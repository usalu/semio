# 🔎️ E2E Flow Forecast After the Blocked Points

Read-only static forecast of [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) (36 calls, driven by [🐍️probe-flow.py](🐍️probe-flow.py)). Nothing was built or run. Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/` (`mcp/`). Schemas were already checked by [🔎️flow-fixture-audit.md](🔎️flow-fixture-audit.md); this report re-checked the handlers and found no argument or `${ref}` mismatch. The failures below are semantic, not schema failures.

## Short Answers

- **`inference_list` is not a stub that always fails.** The text "the real wire protocol has no schema/describe/manifest query command yet" is raised only in `mcp/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:204`, and only for an artifact that has no plugin binding, no open probe and no stored pair. After a successful GIS `artifact_create` the artifact is bound, so `schema` answers `artifactKind` from the binding and `declared_inferences_for_artifact` (`mcp/💡️inference/🔖️declared-inference/🦀️.rs:160`) filters the roster by kind. The message appeared only because the GIS create failed.
- **`inference_get` is the real, permanent stub.** For a declared guest-site service it always answers `PLUGIN_UNAVAILABLE` through `execution_not_wired_error` (`mcp/💡️inference/🛠️tools-and-resources/🦀️.rs:78`, text at `mcp/💡️inference/🪝️execution-and-job-seams/🦀️.rs:26`). That holds after GIS works. A READ never runs the guest and no result store exists.
- **Three more failures are certain, none caused by stalls:** `job_cancel` on a finished job, `inference_get`, and (very likely) `inference_cancel` on a finished job. Another risk, with no verdict until a run: undo and redo may be skipped silently.

## Forecast Table

"Stall" means the note and stdio document-load stall class (session guest seeded by `load_session_document`, 150 s wall, then a 60 s cancel wait). Fix sizes: S under 1 h, M 1 to 4 h, L more.

| # | Call | Predicted outcome | Cause (file:line) | Fix |
| --- | --- | --- | --- | --- |
| 1 | `capabilities_describe` | pass | works today | none |
| 2 | `context_resolve` | pass | works today | none |
| 3 | `artifact_create` note | pass | works today | none |
| 4 | `artifact_open` | pass | works today | none |
| 5 | `artifact_validate` | pass | works today (reads the stored pair directly) | none |
| 6 | `artifact_snapshot` | pass | works today | none |
| 7 | `artifact_export` note | pass after the note rebuild | `mcp/🗿️artifact/🦀️.rs:345`. Note and stdio declare no media output, so the port is the generic `artifact:out` (`mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs:323`). Seeding the session guest is the stall | gated on the stall fix |
| 8 | `resources/read` history | pass | works today | none |
| 9 | `capabilities_search` | pass, but `notecaps` is never used later | fixture gap, see "Fixes" | S |
| 10 | `action_prepare` createAlternative | pass after the stall fix, with a budget risk | `mcp/🔀️dispatch/🦀️.rs:267` runs `ReadHistory` then `PureCommand`. Framework id is mapped at `mcp/🏠️workspace/📨️plugin-artifact-channel/💡️inference-route-and-actions/🦀️.rs:113`. Reserved framework actions skip the view-mode check (`🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/🔌️reactor-app/🛠️runtime-helpers/🦀️.rs:60`). The session load is idempotent per (instance, artifact) (`mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs:115`), so only the first prepare pays it. The preview job's per-turn cost is unmeasured | gated on the stall fix |
| 11 | `action_invoke` | passes, but **probably as `no_change` with no `undoToken`** (unverified) | `mcp/🔀️dispatch/🦀️.rs:478`: when the preview's ops are empty, the report has `NO_CHANGE_WARNING` and `undo_token: None`. History verbs are `ArtifactCommand`s of the VCS layer (`🔌️plugin/👷️job/🏛️reserved/🦀️.rs:239`, host-only lane); it is not known whether the preview emits document ops | S to prove (one run); M if a content-changing action is needed |
| 12 | `history_undo` | **skipped, not failed**, if #11 had no token | probe skips any call with an unresolved `${ref}` and only prints `skipped` (`🐍️probe-flow.py` lines 81 to 85). If a token exists: `mcp/🔀️dispatch/🦀️.rs:752` fans `TransactionUndo` out and passes | S (fixture) |
| 13 | `history_redo` | same as #12 | same | S |
| 14 | `action_prepare` fw2 | pass (same as #10) | `mcp/🦀️.rs:145` | none |
| 15 | `action_prepare` fw3 | pass | same | none |
| 16 | `transaction_begin` | pass | `mcp/🔀️dispatch/🦀️.rs:639` only resolves handles and mints a saga, no guest call and no revision check | none |
| 17 | `transaction_rollback` | pass | `mcp/🔀️dispatch/🦀️.rs:656` revokes the saga handle. fw2 and fw3 stay prepared until their TTL | none |
| 18 | `action_prepare` commitCheckpoint | pass after the stall fix | same as #10 | none |
| 19 | `transaction_begin` tx2 | pass | same as #16 | none |
| 20 | `transaction_commit` | pass; empty-ops members are skipped and the report carries an undo token with zero members | `mcp/🔀️dispatch/🦀️.rs:666`. It does not check the baseline revision | none |
| 21 | `action_prepare` fw5 | pass | same as #10 | none |
| 22 | `action_cancel` | pass | `mcp/🔀️dispatch/🦀️.rs:328` | none |
| 23 | `artifact_validate` (second) | pass after the stall fix; this is the call the stall hit before | `mcp/🗿️artifact/🦀️.rs:282`. It is synchronous: the job is already `SUCCEEDED` on return, and the reply carries `jobId` | gated on the stall fix |
| 24 | `job_get` | pass | `mcp/🖥️ui/🦀️.rs:64` | none |
| 25 | `job_cancel` | **fail, certain: `PRECONDITION_FAILED` "already finished"** | `mcp/🖥️ui/📋️job-registry/🦀️.rs:276`. Validate is synchronous, so its job is always terminal when `job_cancel` runs | S |
| 26 | `artifact_create` stdio txt | pass | works today | none |
| 27 | `artifact_export` stdio txt | pass after the stdio rebuild | same as #7 | gated on the stall fix |
| 28 | `artifact_create` GIS | blocked by the first-input refusal; pass after that fix | [🔎️gis-first-input-refusal-paths.md](🔎️gis-first-input-refusal-paths.md) | being fixed |
| 29 | `inference_list` | **pass** once #28 passes | see "Short Answers". GIS roster row and pack-bound payload contract are in the committed descriptor | none |
| 30 | `inference_run` | likely pass after #28, three risks | `mcp/💡️inference/🏃️run-handler/🦀️.rs:105`. Binding the document reads stored bytes only, no archive load (`mcp/🏠️workspace/🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs:80`). Risks: (a) it opens or routes a GIS instance again, so it goes through the same `InstanceOpen` path as #28; (b) `maximumElapsedMilliseconds` 60000 may be short at interpreter speed (create alone took 66 s in the failing run); (c) the pack-wire-to-JSON result projection (`inference_run_result_value`) was never verified, see [🔎️inference-payload-contracts-fix.md](🔎️inference-payload-contracts-fix.md) | S to measure |
| 31 | `inference_get` | **fail, certain: `PLUGIN_UNAVAILABLE` "declared and executable ... run it with inference_run"** | `mcp/💡️inference/🛠️tools-and-resources/🦀️.rs:78`. Not marked retryable, although the tool description says "retryable gap" (`mcp/💡️inference/🧰️capability-declarations/🦀️.rs:76`) | S (expect it) or M (implement the read) |
| 32 | `inference_submit` | likely pass after #28 | `mcp/💡️inference/📤️submit-and-guest-jobs/🦀️.rs:12`. Starts a job thread and answers at once with `jobHandle` | none |
| 33 | `inference_events` | pass | `mcp/💡️inference/📡️events-cancel-and-approval/🦀️.rs:5` | none |
| 34 | `inference_cancel` | **likely fail: `PRECONDITION_FAILED` "already finished"** | `mcp/💡️inference/📡️events-cancel-and-approval/🦀️.rs:37` calls `request_cancel`, which refuses a terminal job. The GIS descriptor declares no commit action, so the job never parks for approval, and an empty-map summary finishes quickly. It passes only if the guest is still running | S |
| 35 | `conversation_reply` | pass | works today (`shells: 0`) | none |
| 36 | `resources/read` workspace | pass | works today | none |

Scopes are not a risk: the `.mcp.json` scope `inference.execute` expands to `artifacts.read`, `artifacts.write`, `jobs.spawn` (`mcp/🛡️policy/🦀️.rs:27`), which covers every inference tool. `workspace.read` covers `inference_events`.

## Ranked Fixes To Prepare Now

1. **Make the probe say what it expects (S).** Add an optional `expect` field (error code or `ok`) to each call and a final pass/fail count in `🐍️probe-flow.py`. Today a skipped call (unresolved `${ref}`) and an expected error both look like noise, so a 36-call run cannot be read as a verdict. This also removes the silent skipping of #12 and #13.
2. **Fix the three certain fixture failures (S).**
   - #25: cancel a job that is still running, or expect `PRECONDITION_FAILED`. Cancelling `artifact_validate`'s job can never succeed. Use the `inference_submit` job id for `job_get` and `job_cancel` instead (check the id field in `page_value`), and keep one explicit "cancel a finished job" row with `expect: PRECONDITION_FAILED`.
   - #34: the same, since the job is probably finished. Accept `PRECONDITION_FAILED` here, or cancel before the job can finish.
   - #31: expect `PLUGIN_UNAVAILABLE` for now (see 4).
3. **Decide the cancel contract (M, optional).** Cancelling a finished job as a typed error is defensible, but then it must be consistent. The alternative is an idempotent cancel that returns the terminal snapshot. Either way, one test must state it. This removes the #25 and #34 race in the server, not only in the fixture.
4. **Implement `inference_get` as a real read (M).** Retain the last result per (artifact id, inference schema, document generation) when `inference_run` or a submitted job succeeds (`mcp/💡️inference/🏃️run-handler/🦀️.rs`, `retain_guest_job`), and answer it from `inference_get`. Without a prior result, answer a typed `NOT_FOUND` "run it first". This replaces the stub, as the greenfield rules ask, and makes #31 pass. Fix the contradiction with the tool description at the same time.
5. **Make undo and redo testable (S to M).** Prove with one run whether `framework.createAlternative` yields ops. If it reports `no_change`, add a content-changing note capability: `notecaps` (#9) is fetched and never used, so take its first mutating capability id and a minimal input, `action_prepare` and `action_invoke` it, and run `history_undo` and `history_redo` on that token. Keep the framework verbs for the transaction rows.
6. **Measure the GIS run bounds once #28 passes (S).** Time #30 and raise `maximumElapsedMilliseconds` if needed, and confirm the result shape against the output schema (`positionCount`, `routeCount`, `regionCount`, `bounds`).
7. **Nothing to prepare for the stall rows (#7, #10, #18, #21, #23, #27).** They pass or fail with the note and stdio rebuilds. Only watch the first `action_prepare` wall time: it carries the one session load, and later prepares reuse it.
