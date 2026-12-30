# R285 isolated STEP previews and native IFC4 angles

Fresh IFC4.3 STEP imports can parse and build their initial mesh in a dedicated worker. Progress and cancellation cross the message boundary. Browser callbacks cannot obtain an active parser graph through the page's array methods. If the browser worker cannot start, the established local import remains available. Draft replay keeps its established snapshot path.

The page and worker share a content-addressed JavaScript chunk. The HTML carries the worker generation computed from the actual worker and shared chunks. The installer and browser hosts authenticate every asset, reject missing or unreferenced chunks, and refuse a stale HTML generation. The staged package is 64,827 bytes smaller than R284.

IFC4 occurrence angles with a private property and an unambiguous declared project SI radian can be edited in radians. On the retained property set, #1198 changes from `IFCPLANEANGLEMEASURE(0.1)` to `IFCPLANEANGLEMEASURE(-25.E-1)`. English and German edit and history paths preserved source. WebIFC confirmed only #1198 changed across 1,218 records. Chromium and stock Firefox produced the same download SHA-256 `5da99b28a1aa90b040fc60108f5c6fa1d5358d89eb979667c49e7b84102aa274`. Explicit property units, prefixed radians and conversion-based degrees remain outside this editing capability.

| Evidence | Managed run |
| --- | --- |
| Ordinary strict TypeScript and independent package match | `20261230T004045849Z-61098-0ipjjm`, `20261230T004052281Z-61399-d2oqy3` |
| Exact Chromium worker, cancellation, fallback, angle and prior authoring, 14 cases and 116 assertions | `20261230T003805851Z-53358-ngdalu` |
| Stock Firefox 162.0.1 German angle, locale and exact native history | `20261230T003808913Z-53573-aa5kan` |
| Independent WebIFC from the exact Chromium output | `20261230T004018342Z-59818-8y4hxo` |
| Split package asset checks, 3 cases and 10 assertions | `20261230T004004582Z-59208-cyps1d` |
| Pages stage and independent comparison | `20261230T004106131Z-62181-q3c9gr`, `20261230T004109768Z-62386-ijb3xx` |

Five fresh Chromium pages per build interleaved R284 with the exact R285 package on the retained Infra-Landscaping file. Median time to the first finished frame fell from 1,619 to 1,372 ms, about 15%. All ten runs produced identical RGBA, matching diagnostics and byte-exact native IFC exports. The median of each run's longest animation-frame gap rose from 16.8 to 50 ms. The timing does not identify which phase caused that gap. Receipt `20261230T003955567Z-58724-85n0go`. The [worker completion audit](ifc-step-worker-completion-boundary-audit.md) records the remaining investigation.

The R285 inventory is `62cde729585424d66ede8008134145ffd64983cef24c332525aceac17e77e1b1`, nine files and 6,598,201 bytes. The local Pages checkout is verified for the user's commit and push. The full exact Chromium sweep across 222 files is running under `20261230T004052298Z-61398-6z85lw`. System WebKit run `20261230T003938205Z-57906-0256cm` is queued for memory. An earlier diagnostic WebKit attempt exhausted its queue-inclusive timer before native execution was observed. The test runner now starts its execution timer after the managed child is admitted and serves the authenticated chunk.

[Preceding full Chromium sweep](ifc-r284-release.md) · [Local draft evidence](ifc-draft-concurrent-tabs-evidence.md)

System WebKit 605.1.15 rendered and completed a native edit/download from the exact nine-asset R285 checkout in `20261230T003938205Z-57906-0256cm`. Export SHA-256 `de2ef36a09883be961c06e0f1a5b281d57344c95d7bd45edd09ee0844318e614`.

The first complete Chromium run had one fixture failure in the Pages recovery mock: its fixed asset list served the new shared chunk as a 404. The fixed mock serves the verified package roster under both mounts and records the chunk request. The focused case passed 1/8 in `20261230T004903373Z-86130-12v7z7`, with the exact R285 release bytes unchanged. The full rerun is `20261230T004922988Z-87013-on8w7j`.

The full exact Chromium rerun passed 294 cases and 2,956 assertions across 222 registered files. Batch `20261230T004922988Z-87013-on8w7j`, independent terminal receipt verifier `20261230T005720137Z-10811-z0jzhq`, case inventory `6fe9a518de445c4fe87d98aded2d61bd282c15ee1112dbdbe352b6686848c581`.
