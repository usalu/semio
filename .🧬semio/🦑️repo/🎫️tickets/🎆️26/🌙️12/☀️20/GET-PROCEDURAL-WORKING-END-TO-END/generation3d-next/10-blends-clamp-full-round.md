# 10: overlapping blends

Changed: amounts past an edge or face are scaled to the largest that fits (chamfer keeps its ratio); at the limit vanished edges/faces are dropped and coinciding edges welded (full round). The adjacent-edge-length precheck is gone. Result is typed: `BlendJob::adjustments() -> &[BlendAdjustment]` (code, EN/DE text).

Files: `brep/🛠️operations/🎨️blend/**`, law fixture, Rust law test and Manifold oracle under `brep/⚙️engine/⏱️operation-jobs/🧪️tests`.

Open:
- **Not wired to the result-notices contract** (`00-result-notices` did not exist): engine blend operations (fillet, fillet edges, variable, chamfer all/edges/asymmetric) and offset round corners drop `adjustments()`. The one-shot `fillet_edges`/`chamfer_edges`/`fillet_variable` also drop it.
- Cap circle edges with radius >= cap radius still refuse (needs a dome/spindle construction).
- The retained certified-box path (`🧰️box-finish`: "all-edge fillet radius must leave all six stock faces nondegenerate", used by flow) still refuses; it does not use this folder.

Verdict needed: `semio-framework-3d-brep-offset` blend unit tests, engine `blend_law`, `🟦️.test.ts` (nothing was compiled or run).
