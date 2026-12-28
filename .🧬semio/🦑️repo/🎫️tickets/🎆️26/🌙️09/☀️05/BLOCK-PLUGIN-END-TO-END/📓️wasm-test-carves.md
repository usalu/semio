# Block Wasm production graph: test-named crates and formats

Read-only inspection of `🗑️generated/guest-unit-graph-ae223e214c5f.json`, starting at `semio_hub_block_component`, found 15 test-named units selected as libraries. Cargo's selection of a library does not mean its `#[test]` functions are included in the release. Several of these owners currently expose production API outside `#[cfg(test)]`, so removing them as dev-only dependencies would break the build.

Shortest graph paths (package names abbreviated at the standard `semio-s-artifact-stdio-` prefix):

- Block component → Block hub → Puzzle assembly → semio mesh export → OBJ → TXT → `txt-tests`. The TXT facade directly uses production snapshot, mutation, codecs, contribution and application exports from this test-named crate.
- Block component → Block hub → Block 2D → 2D IO read → PDF → `pdf-tests` / `pdf-tests-2`. PDF testkit is also reached through a PDF mutation family. Their roots include production reexports outside `#[cfg(test)]`.
- Block component → Block hub → Block 2D editor → ZIP → XML or deflate → their test-named owners. The XML owner includes production standards and mutation exports.
- Block component → Block hub → Puzzle assembly → semio mesh export → DXF, LAS or PNG → their test-named owners. The DXF test-named owner exports production schema and snapshot types.
- Block component → Block hub → 2D IO read → semio drawing import → image export → GIF → GIF fixture tests. SVG tests are also reached from drawing import.

These are shortest paths in the saved graph, not claims that no alternative paths exist. Block 2D picture import explicitly handles SVG, DXF, DWG and PDF, so broad removal of DWG or PDF would remove an authored user capability. Puzzle assembly's mesh-export dependency currently unifies its `dwg` and `png` defaults even though the assembly's own listed formats do not include DWG. That edge is unnecessarily broad in isolation, but a graph traversal that removes just its mesh-export → DWG edges loses **zero** units: drawing import/export and mesh import retain DWG. Similarly, removing only the direct 2D IO read → PDF edge loses zero units because other PDF routes remain.

The focused long-term opportunity is a production-owned narrow text/format codec boundary, separating codec operations from the TXT app, editor, contribution and schema-test carve. A real cut must cover all consumers: the saved graph has TXT inbound edges from OBJ, PLY and STL families, including their schema, mutation and registry packages. Removing only OBJ → TXT edges loses zero units. Removing only TXT → `txt-tests` loses one unit and is **not** a valid change today, because TXT imports its production exports. A schema-first extraction should preserve real OBJ/PLY/STL behavior and then compare the complete Block unit graph and release artifact size; this audit establishes no measured build-time or binary-size savings for it yet. Do not remove the test-named owner merely to improve the graph count.

Evidence: read-only managed Bun receipts `20261227T125912082Z-88982-lwwvlz`, `20261227T125920333Z-89379-l5xpvm`, `20261227T125930366Z-89806-8tpf99`, `20261227T130047533Z-94682-zhbdw2`, `20261227T130131247Z-97128-gh521n`, and `20261227T130308046Z-3440-u05d2n`. No build, product change, or release modification was performed.
