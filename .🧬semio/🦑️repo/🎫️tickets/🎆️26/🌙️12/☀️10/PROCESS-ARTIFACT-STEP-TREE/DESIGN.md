# 🌳 Process Artifact and Step Tree — Design

## Problem

`process.3d` models processing as ONE stock and a LINEAR `step_payloads` timeline. Every step
(cut / drill / attach) is applied to "the" accumulated solid (`replay_process`), so:

- a cut that separates the stock into several bodies still yields ONE solid handle (the kernel keeps
  disjoint bodies in one shell record, see `connected_lumps` in the brep topology analysis);
- the resulting pieces can not be addressed, selected, hovered or processed individually;
- an attached component disappears into the fused result and is not an object of its own;
- the UI shows a flat step list, not where pieces come from.

## Model: a derivation tree of pieces and steps

```
🪵 Stock (piece "stock")
└─ ✂️ Cut 1 (step, input "stock")
   ├─ 🧱 Piece step-a#0
   │  └─ 🕳️ Drill 2 (step, input "step-a#0")
   │     └─ 🧱 Piece step-b#0
   └─ 🧱 Piece step-a#1
      └─ 🔩 Attach 3 (step, input "step-a#1", component = attachment node)
         ├─ 📎 Component (attachment, the attached solid as its own object)
         └─ 🧱 Piece step-c#0
```

- **Piece**: a solid body. The root piece is the stock (`id = stock.id`). Every other piece is an
  output of a step, addressed `"{stepId}#{k}"`.
- **Step**: consumes exactly ONE input piece (`ProcessStep.input`) and yields `0..n` output pieces.
  - subtractive (cut, drill): the boolean result is split into its connected lumps → one output per
    lump, ordered deterministically (centre of mass, lexicographic x → y → z, then volume);
  - additive (attach): one fused output; the component is exposed as the step's attachment node;
  - disabled: pass-through, exactly one output `"{stepId}#0"` = the input geometry.
- A piece is consumed by at most ONE step (a chain of operations on the same body is a chain of
  steps through `#0`). A piece consumed by no step is a **leaf**; leaves are what the viewport shows.
- `step_payloads` stays the event-sourced, ordered list; its order is a topological order
  (a step's producer always precedes it). The replay cursor still cuts that order.
- A step past the cursor is **pending**. When its producer is pending too, it nests under that
  producer through placeholder output pieces in state `pending` (one per referenced index).
- A step whose input is never produced (its producer is missing, or is evaluated but yielded fewer
  lumps after an edit) is **detached** with state `missingInput`, listed under "Missing input",
  never evaluated, never silently re-targeted.

## Events (CQRS)

| mutation | change |
| --- | --- |
| `create-step` | payload gains the step's `input` (piece id); rejected if that piece is already consumed |
| `change-step-input` (new) | rebinds a step to another piece; inverse restores the old input |
| `delete-step` | unchanged (single step); the editor's "delete step" command emits one history entry: rebind consumer of `{s}#0` to `s.input`, delete consumers of `{s}#k>0` subtrees leaf-first, delete `s` |
| `reorder-steps` | rejected when it would break the topological order |

## Inference: `ProcessTree`

`process_tree(scene, cursor) -> ProcessTree` is a pure, memoized derivation (piece signature =
hash(parent piece signature, step, output index)), exposed to the UI as a typed, schema-first
record (`🧬️schema/💡️inferences/🌳tree`):

```
ProcessTree { root: PieceNode }
PieceNode  { id, label, state: leaf|consumed|pending, volume, bounds, step: Option<StepNode> }
StepNode   { id, label, kind, enabled, state: evaluated|disabled|pending|missing-input|failed,
             attachment: Option<AttachmentNode>, outputs: Vec<PieceNode>, detached: Vec<StepNode> }
```

## UI

- Artifact tree panel: rows for pieces, steps and attachments, expandable; keyboard navigable
  (`role=tree`/`treeitem`, arrows, Enter, Shift+F10 / ContextMenu key), English + German labels.
- Hover: tree row ↔ viewport highlight in both directions (piece mesh, or a step's input + tool).
- Selection: single selection model shared by tree and viewport.
- Context menus (tree rows and viewport bodies):
  - piece: add cut / drill / attach (per workshop capability), isolate, show only leaves, select;
  - step: rename, enable/disable, show state after this step (cursor), insert step before,
    delete step, delete branch;
  - attachment: select, edit component, delete attach step.
- Viewport renders every leaf piece as its own pickable mesh.

## Tests

- Language-agnostic JSON cases: `scene + cursor → expected tree` (ids, kinds, states, counts,
  volumes ± tolerance), run by Rust.
- Third-party cross-check: the same cases evaluated with an independent mesh-boolean library
  (Python `manifold3d` / `trimesh`), comparing lump counts and volumes.
- Mutation vectors for `create-step` (with input) and `change-step-input`, also verified by the
  Python second implementation.
- Browser e2e scenario: cut stock into two pieces, drill one, attach to the other, hover and
  context-menu interactions on rows and viewport.

## Follow-ups found during exploration

- `🧪️tests/👥️two-human/👥️two-peer.test.ts` folds a toy `{steps:[{id,label,enabled}]}` document with
  JSON patches (hard-coded `label: "Cut"`), not the real `stepPayloads` model; port it to the real
  step records (incl. `input`) once the model lands.
- `🧬️schema/🔣️.json` / `🛰️.proto` / `🔗️.graphql` twins were thin (bare objects, empty messages,
  undefined GraphQL types) — completed by the model agent.
- `process_step_from_flow_node` reads tools back as the default box (write-only flow child).
