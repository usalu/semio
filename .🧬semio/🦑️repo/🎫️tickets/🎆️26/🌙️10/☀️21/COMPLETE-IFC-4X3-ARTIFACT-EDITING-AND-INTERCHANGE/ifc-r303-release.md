# R303 edits native fixed-reference start and end stations

R303 added a bounded start and end station editor for the original IFC4.3 gradient sweep #113 of occurrence #107. The authoring path uses the original direct Body ownership and the same frame and geometry checks as preview, then writes one reversible history event. The endpoints 300 and 600 became 325 and 575. The exact native file changed in two typed IFCLENGTHMEASURE tokens on #113. A single changed endpoint writes one token. Mapped, shared, stale and unsupported trims are refused. Out-of-domain and excess-curvature spans leave the source intact.

The original SHA-256 is `d3e6694756815da907bfc278490ce17596a4fac271905b17a9f3e8c0b4dd6d37` and the edited SHA-256 is `5d06456f02b71fc90b01b26a5ae419eecf010c119663a45dcb356026f6e12ede`. Chromium verified the new raster, exact export and saved draft replay through Undo and Redo. Stock Firefox independently verified exact history. WebIFC 0.0.81 re-read both edited fields. The behavior of its tessellator on these native trims is recorded in the [candidate evidence](ifc-fixed-station-candidate.md).

| Evidence | Managed run |
| --- | --- |
| Split build manifest `5f5a527de428b58d87d652a32bc03cd7d53810560b458bbff2335ba068d6325c`, nine assets, 6,674,788 bytes | `20261230T031125246Z-40393-gz8wh8` |
| Two-path source plan and application | `0c126ebee1c759785580e6fde2d35c2950b8e9208f76cfcfb80922cd28d8d06c`, `20261230T031151376Z-41669-2gdnvy` |
| Strict TypeScript, ordinary owner/source and preview checks, exact ordinary closure | `20261230T031159211Z-42180-21h1j6`, `20261230T031206214Z-42497-40plnn`, `20261230T031206213Z-42498-najkt5` |
| Chromium on the pinned build and stock Firefox 162.0.1 | `20261230T031132469Z-40770-9168q0`, `20261230T031132468Z-40773-wz5lr8` |
| German mobile structural accessibility, keyboard focus and axe | `20261230T031231525Z-44020-d9m0wf` |
| Full 14-slice regression, 379 cases and 6,644 assertions in 252 files | `20261230T031206217Z-42496-t7aih3`, `20261230T032124585Z-73083-5vyd3x` |
| Pages staged and separate byte audit | `20261230T031210959Z-42882-e1wsx0`, `20261230T031222080Z-43554-xos06n` |

A longer edit, delete, undo-delete and undo-edit workflow exposed a stale image after the proof cache had been cleared. The native export was already exact. R304 fixed the preview and superseded this checkout. [R304 evidence](ifc-r304-release.md)
