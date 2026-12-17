# 💰 Funded Publication Audit of the Puzzle Kits (2D, 3D, 5D)

Read-only audit made on 2026-12-09, saved by the coordinator.

## Summary

1. **The same unfunded pattern is in all three kits.** In 2D, 3D and 5D, `advance` runs `inverse`, `apply_diff_cold` and `prepare_one_item` and returns `RetainedCloneProgress::default()`. That makes six `ArtifactStoreOneItemPreparation` impls, a Play and a Config one per kit.
2. **Mutation kinds:** 2D has 36, 3D 38 and 5D 41.
   - **Keyed list deltas (`list_delta!`):** 2D has 5 (`PagedList`, with `RetainedClone`), 3D has 6 (`Vec`) and 5D has 5 (`Vec`).
   - **Retained impls:** none of the kits has a `RetainedDiff` or `RetainedMutation` impl. The only one is the 2D meta fragment, `Puzzle2dMetaApply`.
3. **Retained derives on the diff structs:** all three have `RetireOwned`. Only 2D derives `RetainedClone` on its diff and deltas.
4. **What the framework already has:**
   - `RetainedDiff`, `RetainedDiffFragment` and `RetainedDiffApply`;
   - `RetainedMutation` and `RetainedMutationLeaf`;
   - `ItemList` (`Vec` and `PagedList`) and `list_delta!`.

   The gap is a generic keyed-list apply and a generic one-item resident preparation.
5. **Recommendation:** build these two generic framework primitives and leave each kit only its per-kind leaves. Start with 2D.

## Preparation impls

Paths are relative to `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/`.

| Kit | Impl | Unfunded work | Default progress |
|---|---|---|---|
| 2D | `◻️2d/…/✏️editor/🧰️kit/🦀️.rs:59` (Config) | Presumed the same as the Play impl (not read) | Presumed |
| 2D | `◻️2d/…/✏️editor/🧰️kit/🦀️.rs:279` (Play) | `inverse` and `apply_diff_cold` (phase 0), `prepare_one_item` (phase 1) | Yes |
| 3D | `🧊️3d/…/✏️editor/📬️store-preparation/🦀️.rs:106` (Config), helper at lines 63–101 | `inverse`, `apply_diff_cold`, `prepare_one_item` | Yes |
| 3D | `🧊️3d/…/✏️editor/📬️store-preparation/🦀️.rs:331` (Play), through `advance_prepared` at lines 292–326 | `inverse`, `apply_diff_cold`, `prepare_one_item` | Yes |
| 5D | `🖐️5d/…/✏️editor/🧰️kit/💾️store-preparation/🦀️.rs:70` (Play) | `inverse` and `apply_diff_cold` (phase 0), `prepare_one_item` (phase 1) | Yes |
| 5D | `🖐️5d/…/✏️editor/🧰️kit/💾️store-preparation/🦀️.rs:230` (Config) | `inverse`, `apply_diff_cold`, `prepare_one_item` | Yes |

Not inspected: `generation3d` and `generation2d`, which have the same shape and live outside the Puzzle plugin.

## Diffs

| | 2D | 3D | 5D |
|---|---|---|---|
| Mutation kinds | 36 | 38 | 41 |
| Keyed list deltas | Handles, Nodes, Edges, TargetRegions, KindCompatibility (`PagedList`) | Vortices, Objects, Attractions, TargetVolumes, References, KindCompatibility (`Vec`) | Grips, Parts, Fasteners, TargetVolumes, KindCompatibility (`Vec`) |
| `RetainedClone` on the diff | yes | no | no |
| `RetainedDiff` / `RetainedMutation` impls | meta fragment only | no | no |

`ItemList` is implemented for both `Vec<R>` and `PagedList<R, MAX>` (list-delta module, lines 120–184). A generic keyed apply over `ItemList` therefore covers all three kits without migrating the 3D and 5D storage.

Framework locations:
- **Retained mutation and diff primitives:** `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/`, with submodules `🔺️diff`, `🪢️sequence`, `🔎️key`, `🩹️patch` and `🎛️set-field`.
- **`list_delta!`:** `🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs:588`.

## Shareable design elements (from `retained2d-design.md`)

| Element | Generic in the framework today | Shareable |
|---|---|---|
| Keyed list delta apply | Pieces only | Yes: 2D has 5 lists, 3D 6, 5D 5 |
| Row patch apply (`retained_row_patch!`) | Yes | Yes |
| Decide/inverse/close ladder for `RetainedMutation` | Trait only | Trait yes; the leaves stay per kit |
| Resident parent and apply cursor (Clone, Decide, Preflight, Inverse, Commit) | No, copied per kit | Yes: replaces 6 impls |
| Sealer (`OriginalPublicationAssembly`) | Yes (raster) | Yes |

## Decision

The coordinator adopts the recommendation:
- Build a generic keyed-list diff apply over `ItemList` in the framework.
- Build a generic `RetainedOneItemPreparation` resident parent.
- The 2D fragments use these primitives, not 2D-only code.
- 3D and 5D follow once their leaves exist.

Open, not verified: whether the `Vec`-backed 3D and 5D snapshots can use a stepwise clone authority without moving to `PagedList`.
