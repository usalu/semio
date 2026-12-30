# 📋️ Landing order of the PDF editor patches

Paths are from this ticket folder. Apply each with `git apply` from the repository root, in this order, after the go. Nothing here has been compiled or run, except `word-gaps-mupdf.py`.

| # | Patch | Touches | Needs |
| --- | --- | --- | --- |
| 1 | `image-refusal.patch` | PDF editor | live tree |
| 2 | `original-media-refusal.patch` | React shell | live tree |
| 3 | `copied-word-gaps.patch` | PDF editor | live tree |
| 4 | `HOST-SUITES/LANDING.md` steps 1 to 14 | hosts | the host lane's own go |
| 5 | `import-notice.patch` | framework reserved job (guest Rust), React, wgpu, signed-in worker, PDF picker test | 1, 2 and 4 |
| 6 | `accepted-types.patch` | PDF picker, wgpu picker, signed-in worker | 1 and 5 |

After landing: gate run `picker-jpeg6` (`semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests`), the editor suite loop, the TypeScript typecheck of the host lane, and the wgpu shell tests `wgpu-fault-notices`.

Step 5 makes the framework name the loan (`originalMedia` fault parameter) in every plugin's picker job fault. It needs no new host–plugin interface version, only rebuilt plugins: a plugin built before it still shows the generic notice beside its own. Compile `semio-plugin` dependents after it. The image drop and paste patches follow step 6, as `IMAGE-DROP-PASTE/README.md` orders them.
