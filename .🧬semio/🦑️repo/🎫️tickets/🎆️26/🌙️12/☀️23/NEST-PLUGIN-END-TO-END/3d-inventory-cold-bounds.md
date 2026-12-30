# 3D inventory cold bounds

The frozen WASI build reported eight E0277 errors in the 3D CreatePart, DeletePart, CreateContainer and DeleteContainer cold mutation implementations. Their shared admission helper uses the canonical one-item gesture footprint, which requires both `Mutation` and `OpBinary`; the cold implementations named only `ColdMutation` and `OpBinary`. They now carry the actual `Mutation<Nest3dSnapshot, Diff = Nest3dDiff>` bound, matching the existing 2D and neighboring 3D pattern. Forward and inverse asset validation and admission calls remain unchanged.

The ticket SQLite-backed source check passes for all four implementations and both admission calls each; the other four current 3D cold implementations using this helper already carry the same bound. The WASI source reader resolved the inventory crate at 71,882 bytes and 1,070 active lines. No compiler was run; the official build remains the compile and integration proof.
