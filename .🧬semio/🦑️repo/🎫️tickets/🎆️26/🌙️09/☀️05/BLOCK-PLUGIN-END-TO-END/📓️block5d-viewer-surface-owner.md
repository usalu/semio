# Block5D viewer scene surface owner

The ae223 guest compiler reported E0308 in the Block5D viewer Plan and World `scene_surface` calls: the declaration-level `semio_plugin::SurfaceKind` is a distinct type from the scene helper's `semio_plugin::app::SurfaceKind`. Both viewer calls now use the latter explicitly. The Plan window declaration continues using the former, and the World file's unused declaration-level import was removed. The nearby viewer has no other `scene_surface` calls.

The language-neutral fixture `🧫️block5d-viewer-surface-owner.json` and source-boundary check `🐍️block5d-viewer-surface-owner.py` failed on the old code (`20261227T130527694Z-10796-hefe55`) and passed after the change (`20261227T130544718Z-12505-djmu7v`). The pinned nightly Rust parser accepted both edited files (`20261227T130553285Z-12679-qqgpm5`). These checks do not replace Cargo typechecking or browser proof.
