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
