# 🫳️ Node graph gestures and the `editRows` opt-in

Status: contract published first; the implementation status is in `report.md`.

## Opt-in

Set in `NodeGraphScene.capabilities_json`. Every member is optional; an absent member means the renderer emits no such row. The scene must also be editable.

```json
{"editRows": {"insert": true, "insertWired": {"neuronKind": "node", "inputPortId": "in", "outputPortId": "out"}, "delete": true}}
```

`editRows` alone does not switch the scene to the Flow engine (only `engine`, `spotlight`, `noteEdit` or a host snapshot do).

## Rows

All arrive as `nodeGraphEdit` arguments `{"operations":[row]}` (React also adds `surfaceId`).

| Gesture | Row |
|---|---|
| Palette item dropped on the canvas (`insert`) | `{"operation":"insert","kind":K,"neuronKind":N,"x":X,"y":Y}` |
| Wire released on empty canvas (`insertWired`) | `{"operation":"insertWired","neuronKind":N,"x":X,"y":Y,"nodeId":A,"portId":P,"direction":"output"\|"input","newPortId":Q}` |
| Delete or Backspace with a selection (`delete`) | `{"operation":"delete","nodeIds":[..],"synapseIds":[..]}` |

- `x`, `y` are world coordinates of the drop.
- Palette payload: the drag data under `application/x-semio-catalogue-item` (wgpu also takes `application/x-flow-widget`; React also takes `text/plain`). A JSON object with a non-empty `kind` and an optional `neuronKind`, or a plain non-JSON string which is the `kind`. `neuronKind` is `""` when absent. Objects without `kind` (catalogue apps) are not turned into `insert`.
- `insertWired`: `neuronKind` is the declared one. `direction` is the side of the port the drag started on. `newPortId` is `inputPortId` for a drag from an output and `outputPortId` for a drag from an input; when that side is not declared, no row is sent.
- `portId` is the part after `@` of the port record id, as in `connect` rows.

## Other gestures

| Gesture | DAG engine (React and wgpu) | Flow engine |
|---|---|---|
| Connect | `connect`, always | `connect`, always |
| Reconnect | `disconnect` + `connect` in one batch; no renderer emits a `reconnect` row | same |
| Delete key | only with `editRows.delete` | always |
| Palette drop | only with `editRows.insert` | `addWidget` command; `insert` row with `editRows.insert` |
| Wire drop on empty canvas | only with `editRows.insertWired` | React: search spotlight, then `insertWired`; with `editRows.insertWired` the declared row at once |
| Double click | not an edit row. React emits `openInstance` for nodes with `instanceId`; wgpu emits nothing | React: opens a cluster, the search, or `openInstance` |
