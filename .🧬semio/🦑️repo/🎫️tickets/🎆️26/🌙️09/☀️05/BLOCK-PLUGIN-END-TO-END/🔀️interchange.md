# Block interchange

The shared Block exchange enforces its advertised 4 MiB limit on decoded content for plain text and data URLs before accepting documents, archives, or mesh parts. The envelope cap remains an early allocation guard. The JSON fixture exercises a document data URL, comparing the parsed document with the independent `serde_json` library. Boundary tests cover the limit and one byte over it in raw and classified imports.

The current project graph query failed because its sealed Rust partition is missing; the focused Rust test could not acquire memory admission and was cancelled. No test result is available.

Block 3D and 5D imports route OBJ, STL and PLY through the existing Semio mesh deserializers, normalize to GLB, and create representations through the ordinary import command. STL and PLY use the Z-up export frame and are rotated to glTF Y-up; OBJ is already Y-up. The Puzzle assembly tests compare normalized GLB positions with the language-neutral assembly fixture using the independent `gltf` reader, and Block tests exercise exchange and both editor commands. This conversion does not add BRep support.

Fleet test-file also failed to obtain a worker within 20 seconds; no compilation or test pass has been observed.

BRep seam: `SemioBrepToMesh` consumes `SemioBrepSnapshot`, preserves its model frame and units, tessellates at 0.01 model units and reports approximation plus refused faces. `BlockRepresentation` persists only `mesh_url`, without a source BRep or a unit/frame contract. The normal Block import has no typed Semio BRep envelope or channel to preserve those semantics and signal per-face loss. BRep import therefore remains open; blocker g1-m16-997 records the required schema and workflow.

Puzzle 3D Block hub conversion now retains unreferenced vortex kinds when returning to Block and warns when distinct vortex-kind names or noncanonical compatibility IDs cannot survive its catalog contract. A route test exercises these losses.

Block 5D World now emits the common World3d scene instead of summary text: first representation with a usable mesh URL, the persisted 3D camera, grip positions/directions/radii and grip-kind colors. An independent JSON parser checks the language-neutral scene fixture; empty scenes publish no phantom mesh. The 5D editor already declares the scene and JSON test dependencies.

Block 3D and 5D model catalogs now advertise OBJ, STL, PLY and glTF alongside document formats. Each declares direct lossy host IO entries for these source dialects, sharing the editor importer’s size limit and frame conventions rather than relying on a unitless Semio mesh intermediary. These entries checkpoint before and after import and emit a loss notice. Fixture-driven tests check the source catalog and registered routes, then read the imported geometry back through an independent glTF reader. Missing IO crate and test dependencies were added to their manifests; their workspace lockfiles must be regenerated through repo. Existing host component JSON and binary descriptors are stale and must be regenerated together by the owning build. The live Puzzle assembly owner remains `🔨️modules/🧩️assembly` at this time. No compilation or execution result is claimed.

The BRep audit and unimplemented acceptance contract are now detailed in [📐️brep-contract.md](📐️brep-contract.md) and [🔣️brep-acceptance.json](🔣️brep-acceptance.json). The tessellator leaf is not currently mounted in the BRep export conversion, and STEP-to-Semio conversion itself documents source losses.

Subsequent work made the 5D editor and viewer project all authored mesh representations and refreshed the affected Cargo workspaces. The BRep hub gained a bounded in-memory preview for convex planar faces. Block editor import and durable BRep source retention still require integration. See `📓️block5d-world-representations.md`, `📓️block-io-locks.md` and `📐️brep-contract.md`.

The WGPU frame worker's existing inline-source suite passed three tests and 19 assertions, including paging a real GLB byte for byte and stopping a large source read. These checks cover its inline transport, independent of the pending Block import and rendering journey. Large asset references remain a separate archive and export integration gap, documented in `📦️mesh-reference-audit.md`.
