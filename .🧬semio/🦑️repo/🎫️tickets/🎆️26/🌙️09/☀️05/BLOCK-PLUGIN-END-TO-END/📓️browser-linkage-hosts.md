# Board keyboard and drawn scene linkage

Both missing paths appeared in the live worktree after the reported browser-linkage run. The existing Board2d keyboard implementation was left intact; its DOM component test and language-neutral key cases passed 20/20 using the declared Vitest config.

The new World3d drawn-scene module reads individually rendered root matrices, but the canonical rig drawn-scene helper also accounts for deformed mesh bounds. The module now composes both so selection fit retains the rig's posed mesh data while using current root transforms. A focused Three.js bounding-box comparison passed. The full browser linkage and integration have not been rerun.

The separate bounded UI Rust check inspected named reexports from the contract root and their direct owners across live, `84a77a517786` and `52fbb4687f8c`: only `TableBandAxis` is absent from its named owner; the other directly named owners were byte-identical across the three cuts. This lexical check is not a full compiler-closure check.
