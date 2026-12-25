# 🧱️ What one new wall computes again (ccx, 2026-12-24, by reading; nothing measured, sizes are estimates)

Paths below `✏️s/…/bim/…/✳️any/`; `graph/` = `schema/inferences/model-graph/`. Inference takes the delta path (`graph/session:537-553`), not a cold run.

| # | Recomputed | Evidence | Depends on the wall | Size (estimate) | Cut and law |
| --- | --- | --- | --- | --- | --- |
| 1 | Section view: hidden lines over the whole building, in the render turn with unlimited fuel | `editor/modes/edit:25`, `play-app:141-145`, `graph/instance:132`, `view-linework/vertical:104-135`, `graph/plan:615-620` | few bodies change | largest single compute if a section view is active | per-body faces, cuts and edges keyed by solid `Arc` and frame; old section first, update in slices. Law: one body projected per changed solid, linework equals cold. |
| 2 | No early cutoff: an equal recomputed value still counts as moved | `os/modules/inference/field-update:65-66, 95-109`; `graph/plan:285-290, 438-455, 530-532`; `play-app:645-650` | room values of a freestanding wall probably unchanged | most of the background part | compare, keep the old value and its output digest, children hash the digest. Law: a freestanding wall computes Room but no Envelope, Zone or space Quantity; values equal cold. |
| 3 | Full UI refresh, then a second one when analysis ends | `refresh-scope:95-97, 165`, `export-model/scope:14-24`, `analyse-model:89` | mostly not | medium to large | scope from diff collections and inference delta. Law: no library or classification body rendered; skipped equals forced render. |
| 4 | Active storey plan drawn twice | `graph/session:105-107`, `view-linework/plans:31`, `graph/compute:601-603`, `view-linework:85-88` | yes | medium | View takes Plan as parent. Law: one draw per storey and cut. |
| 5 | World scene hashes every mesh again | `render/world:186` | untouched solids not | small to medium | reuse on same solid `Arc` and material colours. Law: one fingerprint per changed solid. |
| 6 | Whole-model copy for display names | `editor/gestures/chain:87`, `schema/snapshot/naming:158`, `graph/session:317-328` | no | small on the house, linear | names per row or patched from the diff. |
| 7 | Dependency hashes of unaffected nodes | `graph/dirty:122, 160` | other storeys not | small to medium | per-kind `touched` by storey. |
| 8 | Linear work per run | `graph/session:538, 780` | no | small | leave until a profile shows it. |

Outside inference: each pointer command of the gesture decodes and copies the view state (`decode-fused` still a patch).

Largest identical-result cuts: #2 for inference (one framework mechanism), #1 for "until drawn", then #3.

Not determinable by reading: whether Family House has an active section view, space conditions, option groups or unnamed rows; whether a render uses the `PREVIEW` session (`graph/instance:105-131`); open panels; pointer commands per wall. A profile must show: command decode and view copy, first refresh per body, background slices, `computed_by_kind` for `DOCUMENT` and `PREVIEW` and how many recomputed values equal the old ones, self time of `vertical_view`, `hidden_lines`, `plan_at`, `mesh_fingerprint`, `named`, `compute::dependency`.
