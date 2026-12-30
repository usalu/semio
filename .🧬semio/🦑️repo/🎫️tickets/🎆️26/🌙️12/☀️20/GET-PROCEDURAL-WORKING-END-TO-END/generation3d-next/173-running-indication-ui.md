# ☎️ 173: the running call is shown

- `PreviewEvalPhase::Running` (tag `running-no-progress`, en/de): the generation3d status shows the operator sentence as `phaseLabel`.
- `FlowEvalSession::running_nodes`: the scene evaluation gives that node's output a `evaluation.running` notice, so it reaches the usual notice footer and inspection; gone with the progress row (done) or on cancel/halt.
- Law: `running_laws` (preview-status; new deps pack-json, dev serde_json, so `Cargo.lock` changes).
- Nothing compiled or run; only `apply-all.sh --check`. Not covered: nodes inside a cluster level.
