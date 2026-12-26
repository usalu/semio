# Paging the in-memory edit

## Done
`HistoryEdit.ops`, `.inverse`, `.meta` are `PagedList`s. The history log has no block that grows with an edit.

## Still one block per edit
| Block | Where | Bytes per mutation | Mutations under a 262,144-byte release grant |
|---|---|---|---|
| `Edit<M>.mutation_meta: Vec<MutationMeta>` | `🧰️framework/🔨️modules/📡️replication/🎮️mutation/✏️edit/🦀️.rs` | about 300 (estimate, not measured) | about 870 |
| `Edit<M>.forwards: Vec<M>` | same file | `size_of::<M>()` | 262,144 / `size_of::<M>()` |
| `FoldEdit.mutation_ids: Vec<MutationId>` | `📡️spr/📜️history/🔁️fold` and the replication history fold | 24 | about 10,900 |

`Edit<M>.inverse` is already paged.

## Why not done in the same change
About 270 lines name `mutation_meta` and about 310 name `forwards`, across `🏪️store`, `🔌️plugin`, `📡️replication`, the writer and gis plugins and the hub. That is beyond the store crates.

## Plan
1. Add `pub type EditForwards<Op>` and `EditMeta` (both `PagedList`) next to `Edit`. Change the two fields. Keep the wire and text formats unchanged: they encode sequences.
2. Replication first (`✏️edit`, `🔗️causal`, `🚪️io`, `🧵️canonical`). Replace slice uses (`as_slice`, `windows`, indexing by range) with iteration.
3. Store: every `reserve_vec` / `try_reserve_exact` / `push` on the two fields becomes `reserve_one_funded` + `push_reserved`, as `inverse` does today. Start with `💧️hydration`, `🎚️config/📥️retained`, `📬️one-item-owners`, `⚙️engine`, retirement and canonical-edit encoding. Functions taking `&[M]` or `&[MutationMeta]` take `&PagedList`.
4. Plugin, mcp, writer, gis, hub.
5. Fold: `FoldEdit.mutation_ids` paged, built with the fold control's paged push.
6. Law: extend `📂️import-reload` (900 mutations, 262,144-byte release grant) without any chunked-`Vec` release in value retirement. Add a law that a store holding a 4,000-mutation edit closes under a 65,536-byte release grant.

## Decoding older edits only on demand (assessed 2026-12-26, not done)

### What opening still reads per history edit
1. Parent history decode: the edit row, every operation's bytes and metadata.
2. Hydration: `decode` of every forward operation into `M`.
3. Store replacement: commits every applied and redo edit. It needs `forwards.len()`, each operation's mutation id (already in `mutation_meta`, else `M::mutation_id`) and `M::may_emit_foreign_steps()`. A current head skips only the fold.

### Why a lazy wrapper behind accessors does not get there cheaply
- `Edit<M>.forwards` is a public `Vec<M>` field, not an accessor. Outside tests 193 lines in 63 files read it; 87 only ask for `.len()`. About 106 need typed operations, many through `&[M]`.
- A wrapper cannot decode in `Deref`: decoding can fail and is metered and cancellable, so every one of those reads becomes a fallible, resumable call.
- Undo, redo, conflict re-projection and sync read typed operations synchronously today. Each needs a "decode this edit" job before it.
- Saving re-encodes every edit from `M` (`history_edit_from_edit`). A row-backed edit must write its original bytes back, which is a second encode path to keep byte-identical.

### Plan
1. `EditForwards<M> = Rows { bytes, count, emits_foreign } | Typed(Vec<M>)`, without `Deref`; `len()`, `emits_foreign(i)` and `typed() -> Option<&[M]>`.
2. Persist the foreign-step flag in `HistoryOpMeta`, so commit needs no typed operation.
3. Hydration keeps rows for every edit before the head; redo entries and edits after the head stay typed.
4. Undo, redo and an expanded history row run a metered decode job over one edit first.
5. Save writes `Rows` back unchanged.
6. Laws: saved bytes are identical after open and save; undo and redo after reload for a row-backed edit; open units do not grow with covered operations.

### Also open
- `load-units-per-phase` (`hydration_by_head_equals_hydration_by_replay_for_fewer_units`) fails before these changes ("receiving decoder absent"), so no passing law shows that a head makes opening cheaper.
