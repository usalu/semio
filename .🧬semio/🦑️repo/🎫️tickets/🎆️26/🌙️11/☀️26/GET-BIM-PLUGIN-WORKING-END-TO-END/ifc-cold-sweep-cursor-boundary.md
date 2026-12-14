# IFC Cold Sweep Cursor Boundary

No candidate was staged. The sweep run implementation is in element-solids/wall-sweeps and is compiled by semio-s-artifact-bim-model-curtain-walls. That crate already depends on semio-s-artifact-bim-model-wall-layout, whose opening-frames module owns OriginalFlatOpeningCuts and whose wall-layout module owns shape_face_ends. No production crate cycle was found.

The existing sweep test file is compiled through semio-s-artifact-bim-model-wall-geometry, which depends on the aggregate inferences crate and the curtain-walls crate. A funded regression must establish the same issued snapshot, paid OriginalWallShapes and completed OriginalFlatOpeningCuts as the existing opening-frames issued-cut test; ordinary runs takes a warm WallLayout and a slice of Cut, and cannot exercise the paid indexed source. No small existing fixture provides that setup directly in the sweep test. The requested cursor also needs controlled retirement, source identity checks, and source-funded profile extent computation; the warm extents_of allocates a Vec.

No claim is made that the dependency graph prevents implementation; the test setup and funded profile preparation need additional work before a correct cursor can be verified. No build was started.
