# 📈 2D Matrix on Wasm 17:36 (src 16:13)

Run 17:46–20:06, archived at `🗑️generated/matrix-v3-1736-2d/`. **104 PASS / 45 FAIL** (12:21: 122/54 with fewer rows; 02:41: 105/71).

## Failure Buckets
- **Harness-invalid (8)**: `2d.res.source-uls`, `mode-modal`, `mode-buckling`, `mode-static`, `mode-index`, `deformation-scale`, `modal-count`, `buckling-count`. A peer's transient invalid TS raised the vite error overlay over the page. Rerun with `--only res.`.
- **Selection wedge (≈31)**: every `2d.edit.*` that selects another entity after two consecutive edits, plus `act.clearSelection/selectAll/setSelectionMode/rotateSelection/scaleSelection`, `focus.entity`. Each passes on a fresh page. Owner: bulk agent (host job-completion delivery) + inspect2d (native law with `deliver_job_completion`).
- **Redo (4)**: `hist.redo-shift`, `redo-y`, `buttons`, `palette-undo-redo`. Mesh fault "Failed · 0/0" is dropped. Owner: redo agent.
- **Checkout (1)**: `ckp.checkout`, nodes don't revert.
- **Results (2)**: `act.setResultDisplay`, `res.source-live`. Results agent.
- **Examples (1)**: `act.setActiveExample`. Replace-stall agent.
