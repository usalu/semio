# GIS signed source cut

The managed snapshot owner held `7d0cc92d90c36a8103e351b8157ed9db888d9e571f35b33c4df56906a4924601` at `/Users/ueli/.lv/o/3f08/c/7d0cc92d90c3`. Run `20261213T003143624Z-82712-yduojy` reported 178,337 files and the `hub-signed-cut-held` marker after the native scheduler compatibility preflight returned. The marker verifies the source handoff. Compile and runtime verification remain pending.

Managed byte comparisons matched the live Map feature commands, Terrain JSON import decoder, Map inference preview schema, and native MCP job projection against the fresh cut. All four differed from the still-running build's `9ad500e40665e317f8f3bfd25b59b824bcbf367fdc342fa82a0768357f53e299` cut. A separate comparison also matched the new Map mounted unit test against the fresh cut. The source capture reported some lockfile inputs unavailable in the local offline Cargo registry. Lockfile normalization occurred within the snapshot.

The new Map tests cover the imported polygon's GeoJSON round trip and inverse mutations in the command layer, and a mounted position move's single Undo and Redo. See [the polygon history review](map-polygon-history-review-2026-12-13.md). The managed mounted test command exited 75 because the workspace dependency store timed out. A mounted imported polygon save, reload, and history run still needs a signed runtime.

The original signed build and its source holder were kept while this cut was captured. The replica probe returned `fresh` and `converged` on this checkout. The fleet census found zero ready workers. No shared source reset, Git mutation, or fleet restart was involved in this handoff.

## Mounted polygon follow-up

The source owner confirmed an independent renewal of the exact cut in managed run `20261213T003626329Z-84363-fy5ap6`. After capture, the mounted suite gained a separate imported-polygon test. It loads the real GeoJSON decoder’s exterior and hole through the registered document text fixture, checks both rings and their trailing ordinates before and after the move and one Undo and Redo, and saves and reloads the moved document through the fixture owner. The earlier mounted position test is still present. The additional test is in the live replica and outside the cut above. The focused geometry and SQLite oracle passed again in `20261213T003824280Z-85081-zyo3bk`.

The final mounted test invocation also stopped at exit 75 before compilation. The retained build and receipt watchers did not report a new signed product. The signed Studio archive acceptance and the new mounted test have no execution result yet.
