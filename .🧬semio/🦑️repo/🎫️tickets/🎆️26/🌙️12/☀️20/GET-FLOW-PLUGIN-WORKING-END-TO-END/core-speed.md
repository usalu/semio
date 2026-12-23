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

## Second pass: incremental canvas and per-input-event work (Rust not compiled)

### Canvas re-projection
- Held slider step, note or image edit, neuron parameter edit and published result write only the touched canvas nodes (`FlowHost::sync_dag_display`, `DagGraphState::fit_content_size`). Untouched node specs are never written, so their cached row layouts stay. A publication touches only previews whose value differs.
- A moved node copies only the moved engine positions (`DagFrameWork.positions`, test: 1 per drag step with 2,000 hidden nodes).
- Selection and hover on the board canvas never project.
- Structural edits (insert, delete, rewire, undo/redo, collapse/explode) still use the full projection; `sync_host_snapshot` writes only differences.
- Reference law: `🖥️host/🧪️tests/🔬️unit/🩹️canvas-patch-laws` (fixture sequences and 120 seeded edits, patched canvas equals a fresh host's projection; TypeScript oracle for the fixture facts, 5 pass).

### Whole-document work removed
| Path | Before | After |
| --- | --- | --- |
| drag step position sync | every node | moved nodes |
| drag step proximity | per dragged port: all wires, all ports, rule check each | one set of wired ports, distance first, rules only for ports in reach |
| wire-drag type refusal (per frame) | rule check on every port | distance first |
| slider and media overlay JSON | every node | visible nodes (all while the viewport has no size) |
| entity geometry `handle *`, drag journal, restore | quadratic | indexed |
| neural `compute_dirty_set` (per evaluation and status) | nodes² + nodes·wires | one pass |
| neural `insert_conversions` | nodes·wires | indexed |
| annotation frame drag | all node boxes · carried | visible carried boxes |

The two neural edits are behaviour-preserving and belong to the engine's owner to review.

### Comments and frames
Drawing and hit targets already used the visible set; `🗒️annotations/🧪️tests/🐘️scale.test.tsx` proves it with 2,000 nodes and 200 frames (wires play no part in that layer), 2 pass; existing tests 11 pass.

### Still proportional to the whole document
- The plugin guest (React graph) projects and serialises the whole scene on every publication, selection included. Sharing unchanged nodes by reference across that serialised boundary needs a delta scene protocol; not built.
- A held slider step on the board host still probes pending evaluation over the whole graph (now linear).
- The on-canvas minimap widget paints every node each frame.
- Gesture release (`sync_from_dag`) reads the whole canvas once.
- `artifact.read` preview overlay walks all neurons per evaluation (linear, only with open artifact shares).

## Third pass: browser path (Rust not compiled)

### Mechanism used
The node graph scene already travels as lanes: child text leaves of the surface, patched by `UiPatch` (`base_revision` must match, applied all or nothing, so no new delta schema and no channel version change). The lanes were cut at fixed offsets, so one length change resent everything after it. `scene_surface` now cuts node graph lanes by content (`content_chunks` / `keyed_content_carrier`): a chunk boundary depends on the record alone and the chunk key is its content.

At 2,000 nodes, one value edit: 1 of 16 chunks, 12,047 of 87,781 bytes (1 chunk for edits at node 0, 3, 500, 1500, 1999). Chunk size grows with the lane (about 1/16, at most ~16 KiB). Laws: `🔌️plugin/🪟️window/🧪️tests/🧩️lane-chunks` (Rust unrun; TypeScript port 5 pass).

### React
Outline node rows are memoised by content: a rebuilt but equal scene renders 0 rows, a selection 1, moving it 2 (`♿️outline/🧪️tests/🐘️scale.test.tsx`, existing outline tests pass).

### Not done
- The guest still projects and serialises the whole scene per publication; only the transport is now proportional to the change.
- The host still joins and parses each changed lane as a whole, and the flow canvas session rebuilds from `hostSnapshotJson`; no per-row merge below the lane.
- Selection and hover still go through the guest (only their lanes' chunks travel).
- Minimap repaints every node each frame; a held slider still probes all pending nodes.
- `rows projected` is therefore not bounded by the touched nodes.
