# Speed at 2,000 nodes and 4,000 wires

Audit rows 7, 8 and 9 of `goal-gap-audit.md`, verified in the code and fixed. Rust was not compiled or run.

## Root
`FlowGraphIndex` (`🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧭️graph-index`): widgets and inbound/outbound wires by id, built in one pass, with `incident`, `reach`, `acyclic_wires`, `list_mapped` and a visit counter. It is used by the projection, node facts, node names, blocked ports and the provisional marks.

## Found and fixed
| Place | Before | Now |
|---|---|---|
| DAG projection: cycle check per wire | walked all kept wires, O(E²) | ranked order; no search on an acyclic graph; same refused wires |
| DAG projection: ports of each wire end | found the widget and laid it out per end | port ids of the projected nodes |
| DAG projection: each node's layout | read every wire | reads its own wires |
| Port layout of a hub | every port against every wire | a set of wired ports |
| Runs-over-a-list | recursion per node over all wires and widgets | one forward pass |
| Blocked ports in the status | compiled the whole graph once per widget | compiled at most once per status |
| Status and progress: queued nodes | list scan per widget | set |
| Node facts: wired controls; names: inputs | all wires per node | index |
| Equal names | counted from 1 each time, O(k²) | next number kept per name |
| Main window: label per node, provisional nodes | linear and cubic | map and breadth-first walk |
| Publishing preview and export results | first wire searched per widget | first wire per target once |
| Focus selection | selection list scan per node | set |
| Outline: peers and result names | all wires per port | maps by wire end |
| Outline: document size | every node, port and wire | pages of 50 nodes, wires and problems; 20 ports and 8 peers per node until expanded |

The outline pages keep `aria-posinset`/`aria-setsize`, follow the selection and have previous/next buttons (English and German).

## One behaviour change
The old list walk gave up after 256 wires. The pass has no limit, so a longer mapped chain now publishes `list`.

## Proof by counts
- `📸️snapshot/🧪️tests/🔬️graph-index`: shared cases and chain, fan and grid, each declared, reversed and with wires turned back. The TypeScript oracle (graphlib) passes. Admission walks 4,000 to 4,087 wires; reach at most 4,000; all node layouts at most 8,000. The Rust test is written, not run.
- `🕸️NodeGraph/♿️outline/🧪️tests`: `🐘️scale.test.tsx` (2 pass) and the existing outline tests (6 pass).

## Open
- A render still builds the index and projects the whole graph (now linear). Nothing is maintained incrementally, so a moved node does not cost only what it touches; that needs a retained projection across the publication path.
- Not examined (other owners): the neural engine's dirty set, conversions and evaluator probe, and the preview overlay.
- Not examined: the board engine used by the wgpu renderer.
