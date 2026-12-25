# 🔎️ Review of the staged tools batches, 2026-12-24

By reading only; nothing compiled. `T2` = `~/.rb/work/tools2/new/…/✳️any`, `E` = `✏️editor`. Trial merges (made with `git merge-file`): `~/.rb/work/review-merge`. 1–10 checked against the source by the reviewer, 11 suspected.

| # | Where | Problem | Fix |
|---|---|---|---|
| 1 | `T2/E/🫧️transient/🦀️.rs:27` | plain overlay drops live's `reserved_stream_id`, `rasters`, `sidecars` | three-way merge, base `tools2/base` |
| 2 | `T2` `🚪️io/🦀️.rs`, `🚪️io/🔎️preview`, Frames window | batch two is older than the merged batch one; three conflicts | keep the `downscaled` re-export and its `pub`; put the picture-size fallback into the `None` branch; merge Model and Frames windows together |
| 3 | `T2/E/🧵️reconstruction-session/🏃️run-job/🦀️.rs:448` | reverts live's `relative_sharpness` | keep live's line and import; the engine track's `~/.rb/work/engine/new` is the current version of this folder |
| 4 | `T2/E/🎛️artifact-editor/🦀️.rs:211,221` | needs `operation_progress_total` and the new measures signature, absent in `~/.rb/rm` | land `~/.rb/work/tools/framework` first |
| 5 | `T2/E/🧪️tests/🔬️unit/🦀️.rs:723` | keyword list 57 of 62 | add `face-selection`, `world-pointer-down`, `-move`, `-up`, `inspection` after `mesh-edit` |
| 6 | same, 817 and 822 | counts 57 | 61 |
| 7 | `T2/E/🚧️retained-commands/🦀️.rs:591` | `faceSelection` missing in the lane test | add it |
| 8 | `🧰️kit/🧭️align-edits/🦀️.rs:88` | nearly collinear ground picks accepted | reject `|cross| <= 1e-3·|b-a|·|c-a|` |
| 9 | `🧰️kit/📐️alignment/🦀️.rs:164` | plane refused when the first point is the centroid | measure against the farthest point |
| 10 | same, 247 | flat cloud: no region, misleading message | minimum thickness per axis |
| 11 | `T2/👁️viewer/🦀️.rs:137` | number fields arrive as floats, `as_u64` gives none | accept whole non-negative `as_f64` |

No layout errors found in the GLB, ZIP, STL, PLY, 3MF and LAS writers.
