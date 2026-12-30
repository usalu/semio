# 🛬️ Landing batch 2

Order, once `batch-check` ends with exit 0:

1. Tell pdf-journeys; stop the served editor if it reloads badly.
2. Remove `🗑️generated/BUILD-HOLD`, then `python3 land-batch.py check` and `apply` (`revert` undoes it).
3. Lock files: `repo dependencies lock` (PDF, note, hub, root).
4. `repo run @semio-tech/framework-renderer-wgpu:generate-browser-closure` (three new files are missing from the renderer lists).
5. One type check for steps 1-22 and the batch (`LANDING-ALL/typecheck-all.sh`).
6. Describe, browser facet, launch, probe (pdf-compile).
7. Browser: all sweeps. First: save after a redaction, four thumbnail drags after a save, bookmark and layer clicks, double-click text edit, phone and tablet, focus ring, renderer memory.
8. Rust groups A, B, D, P, W and the new tests.

Not in the batch: `capacity-head-of-line.patch` (needs `dev playground` booked as a resident service too), landing steps 32-36, signing.

Known gaps: a link on another page to a deleted page stays inert; the native desktop tree still selects on Left/Right; a command in an inactive mode still ends the session; `original-media-source.test.ts` expects a missing "text draft" feature.
