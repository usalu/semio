# 🩹 First Errors of `semio-os-mcp-shell-channel` (tests)

Workspace `Cargo.toml`, revision `stage-resume-gap-20261225T034240-990aab`, checked on g1-m17 at 2026-12-25T05:50:22Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-os-infinite-world-interaction -p semio-os-infinite-board-engine -p semio-os-infinite-board -p semio-os-infinite-board-normal-focus -p semio-os-infinite-board-normal-gestures -p semio-os-infinite-board-normal-scene -p semio-os-infinite-board-normal-model -p semio-os-infinite-board-normal-host -p semio-os-infinite-board-normal-fill -p semio-os-infinite-board-dag-graph -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-folder-pair`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/../🐚️channel/🦀️.rs:236)

```text
error[E0063]: missing field `line` in initializer of `RevisionStamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/../🐚️channel/🦀️.rs:236:59
    |
236 | ...   "historySnapshot" => Ok(AppFrame::HistorySnapshot(RevisionStamp { artifact_id: field_str(value, "artifactId")?, head_edit_id:...
    |                                                         ^^^^^^^^^^^^^ missing `line`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/../🐚️channel/🦀️.rs:236)

```text
error[E0063]: missing field `line` in initializer of `RevisionStamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/../🐚️channel/🦀️.rs:236:59
    |
236 | ...   "historySnapshot" => Ok(AppFrame::HistorySnapshot(RevisionStamp { artifact_id: field_str(value, "artifactId")?, head_edit_id:...
    |                                                         ^^^^^^^^^^^^^ missing `line`
```
