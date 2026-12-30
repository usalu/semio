# Node disable in procedural 2D and 3D

## Audit (by reading, 27 Dec)

Already present and shared:

- neural engine: the `$disabled` parameter (`DISABLED_KEY`, `disables`), a disabled node answers with the `disabled` fault and passes it on; no operator runs.
- flow host: `NodeEvalStatus::Disabled` per node in `project_flow_status_json`, incremental dirty set over tree snapshots.
- flow plugin (`🌊️flow`): menu row, field patch, dimming marks.
- NodeGraph TypeScript: `mod+e` intent (`disableToggleRows`), outline row "Disable/Enable", state text, cluster-level marks, shortcut help (en, de).

Missing in procedural 2D and 3D (the feature was really missing there):

- `nodeGraphEdit` `setNodeParam key=disabled` was treated as an ordinary operator input: 2D wrote a text parameter named `disabled` (no effect on evaluation), 3D refused it as an unknown channel. So `mod+e` and the outline row did not work.
- No context menu row.
- No dimming marks on the top-level canvas.
- 2D cluster levels dropped `$disabled` of nested clusters.

## Design

- Persisted schema: unchanged. `$disabled: true` is an entry of the existing `params` dictionary of `neuron` and `cluster` widgets. Documents without it parse as before and mean enabled; enabling removes the entry.
- One shared rule in the flow model: `Widget::disabled()`, `Widget::with_disabled(off)`, `FlowHostSnapshot::dimmed(status_json)`.
- Mutation: the existing whole-widget leaf (2D `replace-widget`, 3D `update-widget`), so it is saved, shared and undone like every edit. History labels read "replace/update widget".
- Downstream nodes: the existing state of the framework, status `disabled` with the muted mark "Inactive: reads from a disabled node". It is not an error. The `blocked` status stays reserved for wired inputs without a value.
- Re-enabling: the parameter change alters only that node's tree snapshot, so the dirty set recomputes it and what reads from it.
- UI: context menu row "Disable/Enable" (checked when all are off), `mod+e` (existing), muted mark plus text label.
- Law table: `🌊️flow/🗿️artifacts/🌊️flow/🧫️fixtures/📴️node-disable/🔣️.json`, read by the Rust law (serde_json as oracle) and the vitest law.

## Verification (27 Dec)

- NodeGraph keymap vitest with the shared table: 50 passed, 0 failed.
- NodeGraph outline vitest (not touched): 11 passed, 1 failed (`routes unchanged rows to the latest owner after rerender`).
- Rust: nothing compiled or run (no cargo allowed). New laws: flow model `node_disable_tests` (2), one per procedural `node-graph-edit` unit suite (2).
- Not seen in a browser.

## Follow-up (27 Dec, evening)

- Ported to release27 and import27 with `port-node-disable.py` (22 files each; neither tree had any disable support, so engine, flow status, node facts, display, bridge, cluster rows and error words went too). NOT compiled. A second run refuses.
- Release shell: `shell-release-next/44-node-disable.patch` (keymap, mod+e, key help, outline, context menu, cluster-level dimming, en/de labels) and `tests/44-node-disable.patch`. In a patched clone: keymap 85/85, key help 4/4, outline 10/10, cluster level 26/26.
- Inside clusters the context menu row now comes from the level's own widgets (`withDisableRow`), so it acts there and no dead row is offered. In the native wgpu shell the Rust row still knows only top-level nodes.
- Writers of a `disabled` input: the only path that could write one was `setNodeParam` through `param_patch` (top level 2D and cluster levels), which now branches first. `setWidgetInput` refuses an undeclared port, `patchFlowWidgets` changes sliders only.
- Outline failure `routes unchanged rows ...`: present in a run made before any TypeScript source was changed, and noted by the Space programming ticket (`ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/alignment-audit.md`), so not ours. Cause by reading: `OutlineNodeRow` is memoized ignoring callbacks while its `latest` ref only updates on render. Left alone.
