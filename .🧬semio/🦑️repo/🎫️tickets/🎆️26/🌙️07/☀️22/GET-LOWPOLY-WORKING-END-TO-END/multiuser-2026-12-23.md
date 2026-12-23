# Multi-user: convergence and undo, 23 December 2026

E = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`

## How the framework does it (read in source)

- Undo is an event, not an inverse edit. `ArtifactCommand::Undo` picks the author's last edit (`UndoPolicy::TransformAgainstConcurrent`), appends a `Revert` transition and the document is the replay of every other edit in clock order (`🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump`). The one shortcut (tail step) applies only when nothing came after, and it folds a prefix forward; it does not apply the inverse either.
- Every replay calls `diff(base)` again. An intent leaf (move by an offset, turn by an angle, a stroke of dabs) is derived on the base it meets. Stored inverses are recomputed against that base.
- A replay in merge mode drops (quarantines) an edit whose outcome `MergePolicy::Normal` rejects, `Error` or worse, and a history step whose report blocks is refused.
- The law `assert_undo_keeps_replicas_converged` states the consequence: a dependent edit whose target is gone "folds as a no-op with a warning. Never Error or Fatal".

## Decision

1. **Keep the absolute inverses.** `set-vertex-positions` (and through it move, rotate, scale) and `edit-paint-layer` record the exact previous values on the base they replayed on. They never run over another user's later edit, so the premise of the audit (finding 8, `expectations` point 1) does not hold for the document store.
   - Rejected: relative inverses (`-offset`, `-angle`, `1/factor`): f32 round trips do not restore the bits, and nothing would execute them.
   - Rejected: a "vertex still where I left it" check: it needs the post-state in the leaf, breaks non-destructive history editing, and solves nothing replay does not.
   - Rejected: pinning paint and motion to a base revision: it turns ordinary concurrent work into conflicts.
   So: undo alone restores exactly (replay of the same leaves); undo beside another edit yields exactly that other edit on the common base.
2. **A vanished target is a warned no-op, in every mutation** (`lowpoly_vanished_target`, `mutation.no-op`): object, mesh, layer, group, or every named vertex gone. Before, it was `Error`: the receiving replica quarantined the edit while its author kept it, and the undo that removed the target was refused. One law over every kind (`🧪️tests/🧫️fixtures/👻️no-op-folds`, 45 cases; a kind without a case fails): one warning, empty diff, empty inverse. The editor still refuses such a command when it is authored.
3. Some vertices gone: unchanged, the rest move, Warning `partial`.
4. Fill stays a set of pixel runs: the region is what its author saw; its runs overwrite by clock order. Undo of either side restores the other's pixels by replay.

## Concurrent topology edits

The authority orders events; both replicas fold the same log. So the decision is taken in the fold, where the mesh the leaf meets is known:

- `splice-mesh` and `create-mesh` write absolute records, so they state the **mesh handle** they were made on (`base`). If the mesh there is another one, the leaf folds as Warning `mutation.precondition-drifted`: nothing is written, the document stays as the others left it, the history row says so ("Precondition drifted" / "Vorbedingung nicht mehr erfüllt"). Split parts of one change chain their bases.
- Motions and `set-vertex-positions` name vertex indices, so they state the **topology identity** (`topology`: vertex count, half-edge connectivity, face loops; no positions). Positions moved by others do not drift them; renumbering does.
- Rejected: conflict targets (they only address, they cannot judge content); refusal at the authority (the authority cannot read the document, and an `Error` outcome quarantines one side only); replaying topology changes as intents (they are stored as results; an operation-intent leaf per kernel operation would be a new mutation family in the modeling area); guarding motions by the full mesh handle (two users moving different vertices would collide).
- Consequence for history editing: changing an earlier step that alters the mesh leaves later baked mesh changes, and later motions after a topology change, without effect, with the same warning. Before, they wrote stale indices.
- Extrude-vs-move is ordered by the clock: whichever is later folds with the warning; the earlier one holds.
- The loser is the later edit. The only message is the history row's framework wording for the code; lowpoly adds no notice of its own.

## Layer identity

`LowpolyPaintLayer.id`, minted from the authoring seed (empty on the layer an object is born with). Layer leaves carry `layerId`; the edit follows the layer through another user's insert, remove or reorder. Without `layerId` a leaf addresses by index. Object ids are already minted from the seed; group member collisions fold as `precondition-drifted`.

## Limits (open)

- Edge and face indices are not named by any replayed leaf; a future leaf that does must carry `topology`.
- Object-mode gumball emits absolute `move-/rotate-/scale-object` values: a later change of the same object by another user wins whole.
- GraphQL, proto and TypeScript mutation mirrors of the new fields: `requests/mirrors.md`.
- No browser journey with two users.

## Changed

- Snapshot: layer `id`, `layer_position`, `new_layer_id`, `mesh_topology_id`, `renumbered_since`, `mesh_changed_since`. Diff: `lowpoly_vanished_target`, `lowpoly_drifted_target`.
- Every mutation folder with a target: diff and, where needed, inverse. New optional payload fields and their JSON schemas; SQLite column `layer_key`; TypeScript snapshot type.
- Editor: `lowpoly_fit_leaves` stamps `base`/`topology`; paint commands stamp `layerId`.
- `mutate-lowpoly-1/🐍️.py`: folds, `layerId`, `topology`, `base`, `meshState`, empty layers.
- Tests: `✏️editor/🧪️tests/👯️multiuser` (motions, extrude beside move, two extrusions, delete, stroke, fill, layer changes, layer reorder and removal under a stroke, undo of an added object, the framework undo-merge law); no-op fold law in `🧬️mutations/🧪️tests/🔬️unit`.

## Verification

- Independent Python implementation: `multiuser-vanished-oracle.py`, 64 run (selection and paint vectors, 45 fold cases, topology identity), 0 failed.
- Rust: not compiled, not run. The lane run `multiuser` was ended at 22:02:05 with exit 75 ("lane reordered: wait for a good full check, then queue again"). After a good full check, queue: `test -p semio-s-artifact-lowpoly-lowpoly-mutations -p semio-s-artifact-lowpoly-lowpoly-mut-geometry -p semio-s-artifact-lowpoly-lowpoly-mut-paint -p semio-s-artifact-lowpoly-lowpoly-editor --test lowpoly_geometry_mutations --test lowpoly_paint_mutations --test lowpoly_editor_multiuser` (run the mutations package alone, without `--test`, so its unit law runs).
