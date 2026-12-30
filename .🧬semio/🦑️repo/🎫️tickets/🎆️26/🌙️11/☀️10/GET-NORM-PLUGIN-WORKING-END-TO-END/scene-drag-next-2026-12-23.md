# Cheaper drag step, next three changes (read 2026-12-23, plan only)

Follows `scene-drag-step-2026-12-23.md`. Nothing here is installed, compiled or measured; counts come from source and the golden scenes of the examples. **Recommendation: none of the three tonight.** No patch: 1 and 2 are not mechanical enough to write without a compiler, 3 is not worth doing.

## 1. No copy of unchanged entities

**Who reads `scene.entities` (outside tests):** 208 lines.

| Use | Lines | Under the new type |
|---|---|---|
| iterate, index, length | 93 | unchanged |
| `&scene.entities` passed on | 52 | call sites unchanged if the helpers change their signature |
| clone or move out | 48 | 15 editors do `scene_of(..).entities.into_iter()`: this would deep-copy every entity, change to `iter()` |
| write | 11 | see below |

**Shape:** a type `Entities(Vec<Arc<SceneEntity>>)`, not a bare `Vec<Arc<_>>`. Its `iter()`, `Index`, `IntoIterator for &Entities` yield `&SceneEntity`, so readers do not change. A `Deref` to `[SceneEntity]` is impossible (the values are not contiguous), therefore:

- 23 helper signatures `&[SceneEntity]` become `impl IntoIterator<Item = &SceneEntity>` (13 `role_legend` copies; `gamma_legend`, `case_layers`, `field_legends`, two `fire_track`, `traffic`, `travel::track`; shared `mode_track`, `used_layers`, `role_legend`).
- `Fragment` and the norm `Out` accumulators keep `Vec<SceneEntity>`; the fragment cache wraps the entities once on admission (a move). So EN 1990 and EN 1991 writes on `out.entities` stay.
- Writers of the scene: EN 1999 time tracks and EN 1996 details use `iter_mut` over all entities. With copy-on-write that copies everything unless they first pick the indices and then write only those. DIN 18599 ghost, scene builder, canonical sort: trivial.
- By hand: `ToValue`/`FromValue` of the new type (wire form unchanged, goldens must stay byte-identical), and `Arc::ptr_eq` before the deep compare in validation (`SceneEntity` has floats, so `Arc` equality does not shortcut).

About 40 files in shared code and ten norms.

**Saving per drag step:**

| | EN 1994 | EN 1997 |
|---|---|---|
| deep entity copies, test path | about 9,920 to about 0 | about 2,340 to about 0 |
| deep entity copies, editor | about 4,960 to about 0 | about 1,170 to about 0 |
| deep compares | about 4,960 to at most 81 | about 1,170 to at most about 40 |

Rebuilt fragments are built new as today. This is the change that lowers the budget test.

**Risk: medium.** Wide, touches every norm, a missed `into_iter()` silently keeps a full copy (make the by-value iterator not exist, so the compiler names each site).

## 2. Lower and serialise only what changed

**How the shell receives it today:** each scene lane is its own paged carrier, cut into content chunks, so the reconciler republishes only what differs. Transport is largely there:

- the web `World3dHost` applies `instancesDeltaJson`;
- the meshes lane can name content-addressed texts (`SceneContent`);
- norm uses neither: `instances_delta()` exists in its lowering and has no caller.

**What is missing is on the producing side:** `lowered_viewport` builds a new tessellator, tessellates every visible entity, serialises every mesh and instance, then `plan_pages` keeps one page.

**Proposal:** a per-window cache per entity: parts, mesh JSON, instance JSON. Page planning needs only the cached lengths. Entries not seen in a step are dropped. The key must hold the content hash, level of detail, playback frame, deformation scale, **glyph size** (derived from the scene bounds: a drag that grows the bounds changes every glyph), colour ramp and domain; instance records also selection, hover and language. Then, in a second step, publish `instancesDeltaJson` against the previous page.

**Saving per drag step** (the moved entity's page):

| | EN 1994 | EN 1997 |
|---|---|---|
| entities tessellated | about 4,960 to 81 | about 1,170 to 18 (plus the settlement field) |
| meshes and instances serialised | all to those of the 81 | all to those of the 19 |

The resting accessibility tree stays at one node per entity (4,960 / 1,170); paging it like the geometry is a separate change.

**Risk: medium to high.** A missing key part shows stale geometry with no error. It needs a law "cached lowering equals a fresh one" over random edits, playback and selection, in the style of `incremental_equals_full`. Shared app-surface only, no norm code. Gives the user more than change 1; no test times it, so add a timed case first.

## 3. `row_texts`

It builds the value tree of the document and hashes every row, once per step. The large documents have about 61 beams or footings plus a few dozen other rows, against 4,960 / 1,170 scene entities. The value tree is shared by revision with the other readers of that document. **Expected saving is small; do not change it.** Its own list of entities is computed three times per step, also negligible. If a profile shows otherwise, keep row hashes per collection and rehash only rows that compare unequal (saves about 74 of 75 row hashes, not the tree).

## Order

1. After the large runs: one profile of the drag test and of one editor step.
2. Change 2 (shared, what the user feels).
3. Change 1 (all norms, what the budget test measures).
4. Change 3 only if the profile names it.
