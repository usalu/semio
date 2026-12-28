# Camera ownership

The projection snap driver imports `setWorldCameraOwned` to claim the active camera while writing its projection matrix and releases it on cleanup. The canonical clip-planes module already exposes `worldCameraOwned`, which tests the `world3dCameraOwned` user-data mark; both the orbit LOD and projection rig honor that mark. The missing setter now writes that same mark on the passed camera without changing other user data.

The focused Bun test initially failed on the missing named export. After restoring the setter, all four clip-plane tests passed, including claim, independent-camera isolation, release and preservation of other user data using Three.js cameras. A language-neutral ownership fixture records the expected results. Full distribution linkage remains for the coordinator to rerun.
