# Live result previews: vocabulary (as approved in `interaction-result-previews.md`, with the names that are built)

- Display item `{"kind":"result","id","role"}` without parameters: the edges of what this tool's commit would build for the current context. While a newer one computes, the last one stays in tone `warning`; refused or never computed, nothing. The objects it consumes are drawn faded. Display value: `{"kind":"result","id","role","lines":[[from,to],…],"tone"?}`.
- Path root `result`: `status` (`computing`, `ready`, `refused`), `progress` (0..1, while computing), `refused` (code) and `reason` (`{"en","de"}`), and when ready the measures below. A missing one is null, so its row hides.
- The kernel runs in slices of about 2 ms, one command `previewResult` each. A window has one slot and one hop on its way; a newer request replaces the waiting one, a changed radius lets the running one finish so that dragging keeps showing results.
- A commit takes the finished edit, so it builds what was shown. Not finished: the tool waits in its final state and is committed by the hop that finishes the edit; `x` cancels.

| Action (exact parameters) | `result` members |
|---|---|
| `solid.union` {`targets`} | `volume`, `overlapVolume`, `parts` |
| `solid.intersection` {`first`, `second`} | `volume`, `parts` |
| `solid.difference` {`base`, `cutters`} | `volume`, `removedVolume`, `parts` |
| `edit.split` {`targets`, `cutters`} | `volume` and/or `length` (sums), `parts` |
| `edit.trim` {`targets`, `cutters`} | `volume`, `removedVolume` and/or `length`, `removedLength`, `parts` |
| `edit.fillet` {`edges`, `radius`}, `edit.chamfer` {`edges`, `distance`} | solid: `volume`, `volumeChange` (signed); curves: `length`; `parts` |

The result kinds `booleanUnion`, `booleanIntersection`, `booleanDifference`, `split` and `trim` of `command.finish` are removed. Refusals: `union-needs-two`, `select-solid-operand`, `not-solid`, `no-kernel-solid`, `empty-shape`, `select-to-cut`, `select-cutter`, `not-a-cutter`, `vertical-cutter`, `cutters-miss`, and those of `solid-edge-vocabulary.md`.

Difference from the approved text: `previewResult` is an ordinary command, not one of the framework's latest-wins lane, which no shipped plugin uses. A pointer move waits at most for one slice and its short publication. `join`, `explode` and `surface.extrudeCrv` keep `command.finish` (not part of this task).
