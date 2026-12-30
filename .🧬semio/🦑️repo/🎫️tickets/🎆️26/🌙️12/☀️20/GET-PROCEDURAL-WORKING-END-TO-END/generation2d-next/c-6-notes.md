# 🧾️ c-6: one record of what was last shown (patch only)

`c-6-shown-record.patch`, last slot of `apply-c.sh`, after `408-one-refresh` (needs its `UiShown`). Nothing compiled or run.

- `Generation2dInstanceOperationOwner`: `rendered_evaluations: [Option<u64>; 2]` → `shown: semio_plugin::UiShown`, keys `document` and `generation`.
- `generation2d_evaluation_digest` uses `UiShown::digest`. The digest is only compared with the one noted before, so behaviour is unchanged.
- c-2's open law: `one_revision_builds_one_graph_payload` now also hands a canvas new words on an unchanged revision (one build, then none). The process-wide words are changed only inside that law, so no second law races its build counts.

Check: `sh generation3d-next/apply-c.sh --check` from the repo root. Run: the generation2d edit-mode and editor tests.
