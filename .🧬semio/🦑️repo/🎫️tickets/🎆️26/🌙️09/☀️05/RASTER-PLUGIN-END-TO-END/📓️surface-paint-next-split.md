# Next split of `semio-framework-surface-paint` (prepared 2026-12-24, not applied)

Now 3,805 of 4,000 active lines (largest cfg set, `🌐️wasm-session` included). Target 3,000: move 805 or more. Paths relative to `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

`RasterHost` inherent `impl` blocks must stay in its crate, so only the parts that do not need it can leave.

| # | Move | Lines | To | Needed for it |
|---|---|---|---|---|
| 1 | `🌐️wasm-session` (whole module) | 262 | new `surface-paint-session` above paint, re-exported by the `semio-framework-surface` facade | verify it calls only `pub` `RasterHost` items; `paint::RasterSession` moves to the facade path |
| 2 | `✍️gesture/👣️retouch-preview` (whole module) | 81 | `surface-paint-stroke` | `begin` takes layers, paint buffers, brush values and the selection coverage instead of `&RasterHost` |
| 3 | `🕹️transform-tool`, everything before the first `impl RasterHost` (lines 1-217) | 217 | new `surface-paint-transform-tool` below paint | split into its own file |
| 4 | `🔤️content-tool`, lines 1-134 (state, shape outlines, text hit) | 134 | new `surface-paint-content` | split into its own file |
| 5 | `🎯️picking`, lines 1-89 (screen rect and query types) | 89 | `surface-paint-document` | split into its own file |
| 6 | `📥️image-upload`, lines 1-81 (`UploadQueue`) | 81 | `surface-paint-document` | split into its own file |

Sum 864, remaining about 2,940. Line numbers are from today; re-read before cutting.
