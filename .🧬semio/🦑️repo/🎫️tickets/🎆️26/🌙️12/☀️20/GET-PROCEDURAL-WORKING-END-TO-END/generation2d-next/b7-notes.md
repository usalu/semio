# 🕸️ b7: one graph-authoring crate for generation2d and generation3d (patch only)

`b7-graph-authoring.patch`, `patch -p1 -F0`, in `apply-b.sh` directly after `3d:306-graph-authoring-and-clipboard`. Add the line `2d:b7-graph-authoring` there; `apply-b.sh` and `apply-all.sh` were not edited.

## Checked
- On copies: stack B up to 306, then b7, then 307 and 308: no rejected hunk.
- `99-remove-readtext` reported "No file to patch" for one hunk in that scratch run (its copy step, not traced); nothing b7 touches.
- Changed Rust parses with rustfmt. **Nothing type-checked, compiled or run**, oracles included.

## Crate
`🌀️procedural/🫀️foundation/🕸️graph-authoring` (`semio-s-procedural-core-graph-authoring`).
- Surface: `GraphDocument { name, host, leaf }`, `GraphHost`, `GraphLeaf`, `Authored`, `author`, `copy`/`Copied`, `cut`, `paste`, `paste_target`, `PasteBuild`, `PASTE_WIDGETS_PER_STEP`, `param_patch`, `notice_message`.
- Each app keeps in `✏️node-graph-edit`: `GRAPH` (name, operator host, mutation leaves) and its clipboard schema. 2D also keeps the paged hand-over of a long paste (`paste_fragment`, `pages`, `stepped_arguments`).
- Both `🧩️authoring` and `📋️clipboard` modules are gone; no re-exports.
- One table: `🧪️tests/🧫️graph-authoring`, `🧫️clipboard` (notice codes without the document prefix), `⚖️laws/🦀️.rs` included by both apps' unit tests, one pair of `🔬️oracle` files.

## Paste inside a cluster
Why it never worked: the canvas already sends `setClusterView {view:{path}}`, but neither generation editor declares that command, so the open path was never stored; the paste hooks see only document, config and placement.

- **generation2d: fixed.** `setClusterView` command, `clusterPath` in the main window config (all schemas), `paste_emit` reads it. A path that no longer names a cluster pastes on top. Law `paste_lands_in_the_open_cluster` plus oracle.
- **generation3d: still open.** It has no window config for the graph window; its graph camera lives in `Generation3dConfig`. Needed: a `clusterPath` there (schema, mutation, about 20 config fixtures), the same command, and `&path` instead of `&[]` in `🪟️artifact-editor-impl` `paste_emit`. The crate already takes the path.

## Also open
- A long paste into a cluster is placed in one step (no progress or cancel).
- Not traced: whether the framework keeps a `cluster::inner` target in the selection (copy and cut inside a cluster), see `16-notes.md`.

## After applying
Refresh locks (new crate), regenerate generation2d descriptors (new action), then the generation2d and generation3d editor-routes tests and `bun test` of the crate's `🔬️oracle`.

## Review pass (patch regenerated, still nothing compiled or run)
Would not have applied or compiled, now fixed:
- The 2D `🔬️unit` hunks were rejected after `b4-length-unit` (2 of 2); `replay` now also sets `length_unit`.
- The crate called the unimported `widget_id` (now `widget_id_for`).

Behaviour, fixed:
- `set-cluster-path` was missing from `field_set_mutations_text!` of the 2D graph window, so its canonical encoding would fail at runtime.
- A long paste into a cluster now takes the stepped route (progress, cancel): `PasteBuild::begin` takes the level path, `finish` splices the level back, `Pasted::Stepped` and `stepped_arguments` carry the path. A stale path still pastes on top (`open_path`). A canvas `paste` row with a path is stepped too.
- The reset refusal of an operator input names German too.
- Laws: the open-cluster cases run one-step and stepped; the paged law also checks the path hand-over.

Checked on copies: all of stack B with b7 after 306 (307, 308, 194 to 197 included) applies with no reject; changed Rust parses with rustfmt. Undo of a cluster paste is one `update-widget` of the cluster, whose inverse restores it whole.

`99-remove-readtext` "No file to patch": not real. With the files `apply-all.sh` itself copies, all 69 file sections apply, exit 0; the earlier scratch run had copied too little.

Still open: generation3d has no open-cluster path or stepped paste route; texts over `PASTE_STEPPED_BYTES` (163840) are still placed in one step; `begin` and `finish` are each one step.

## MoveFrame arm (patch regenerated, nothing compiled or run)
`NodeGraphAuthoringRow::MoveFrame` was added to the tool machine after b7 was cut; `Level::apply` had no arm. It now does nothing: a generation graph holds no frames, and the Flow editor's `moveFrame` of a node that is no frame moves nothing either (no leaves, so nothing to undo, no notice). Case `move-frame-moves-nothing` added to `🧫️graph-authoring` (second case, clear of the c-12…c-14 appends); the oracle already ignores the row.
- `Level::apply` is the only exhaustive match on the enum in the patched procedural tree; `operation()` and Flow's conversion already cover all ten variants.
- Scratch copy: all 66 patches of stacks B and C (b7, c-7…c-14 included) apply; c-12…c-14 unchanged.
- Until b7 is applied, the live generation2d `🧩️authoring` match lacks the arm as well, so the live tree should not compile there; b7 deletes that module.
