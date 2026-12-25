# 🧪️ Dry run of the features on a clone of r6 (2026-12-24)

`patch -p1 -F1`, stacked in this order on `/private/tmp/r6-dry-build` (a throwaway clone; l3 is not built yet). Crate splits and the artifact-access patch were NOT applied first, so `…-on-l1-split` patches may behave differently on l3.

| patch | failed hunks, files |
| --- | --- |
| `tiles-partial-images-host-on-l1-split-r2` |  |
| `region-recomposite-on-l1-split` | 2 out of 3 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs;No file to patch.  Skipping...;1 out of 8 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/🧩️compositing/🦀️.rs;1 out of 2 hunks failed in F/🔨️modules/🔲️pixels/💄️layer-style/🖼️render/🧪️tests/🦀️.rs |
| `held-strokes-kept-on-l1-split` | 3 out of 3 hunks failed in -;2 out of 4 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/✍️gesture/📌️held-previews/🩹️patch/🦀️.rs;1 out of 8 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/✍️gesture/⏳️settling/🦀️.rs;3 out of 3 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/✍️gesture/🖌️live-stroke/🦀️.rs;1 out of 10 hunks failed in F/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx |
| `tiles-changed-only-host` |  |
| `feature-export-profile-on-l1` | 1 out of 1 hunks failed in X/✏️editor/🎞️reserved-import/📂️file/🦀️.rs;1 out of 1 hunks failed in X/✏️editor/🎞️reserved-import/🦀️.rs;1 out of 2 hunks failed in X/✏️editor/🎞️reserved-import/🪜️base64/🎨️colour/🦀️.rs;1 out of 1 hunks failed in X/✏️editor/📋️clipboard/📌️paste/🦀️.rs;1 out of 2 hunks failed in X/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs;1 out of 2 hunks failed in X/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/♾️any/🦀️.rs |
| `feature-layer-styles-on-l1` | 1 out of 2 hunks failed in X/✏️editor/🖥️app/🦀️.rs;1 out of 1 hunks failed in X/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio;1 out of 4 hunks failed in X/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts;1 out of 4 hunks failed in X/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs;1 out of 2 hunks failed in X/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts |
| `notices-image-hub-on-l1` |  |
| `feature-svg-json-export-on-l1` | 1 out of 3 hunks failed in X/✏️editor/📌️panels/🔍️inspection/🦀️.rs;3 out of 7 hunks failed in X/✏️editor/📤️export/🧵️work/🦀️.rs;1 out of 3 hunks failed in X/✏️editor/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs |
| `feature-accessibility-raster-on-l1` | 1 out of 1 hunks failed in - |
| `feature-paint-host-tool-status-on-l1` |  |
| `feature-history-announcement-on-l1` |  |
| `feature-psd-import-on-l1` |  |
| `feature-psd-export-on-l1` |  |
| `feature-ora-on-l1` |  |
| `feature-content-fill-on-l1` |  |
| `feature-pen-registration-on-l1` | 1 out of 1 hunks failed in X/✏️editor/🎭️modes/✏️edit/🛠️tools/🦀️.rs |
| `feature-pen-on-l1` |  |
| `feature-pen-react-on-l1` |  |
| `feature-pen-wgpu-on-l1-split` | 1 out of 1 hunks failed in -;1 out of 8 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs |
| `feature-view-rotation-on-l1` | 1 out of 1 hunks failed in - |
| `feature-view-rotation-react-on-l1` | 2 out of 12 hunks failed in F/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx |
| `feature-view-rotation-keys-on-l1` |  |
| `feature-view-rotation-wgpu-on-l1-split` | 1 out of 9 hunks failed in F/🔨️modules/🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs;1 out of 2 hunks failed in F/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs |
| `feature-conflicts-on-l1` |  |
